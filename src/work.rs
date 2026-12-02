use anyhow::{Context, Result, bail, ensure};
use std::ffi::{OsStr, OsString};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use wait_timeout::ChildExt;

pub type Args = Vec<OsString>;

pub fn args(words: &str) -> Result<Args> {
    let parsed = shell_words::split(words).context("invalid command quoting")?;
    ensure!(!parsed.is_empty(), "expected a command");
    Ok(parsed.into_iter().map(Into::into).collect())
}

pub struct Run {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub seconds: f64,
}

impl Run {
    pub fn require(self, label: &str) -> Result<Self> {
        ensure!(
            self.status.success(),
            "{label} failed ({}): {}",
            self.status,
            self.diagnostic()
        );
        Ok(self)
    }

    pub fn diagnostic(&self) -> String {
        let mut output = self.stderr.clone();
        output.push(b'\n');
        output.extend(&self.stdout);
        let start = output.len().saturating_sub(2500);
        String::from_utf8_lossy(&output[start..]).trim().to_owned()
    }
}

pub fn run(path: &Path, argv: &[OsString], timeout: Duration, input: Option<&[u8]>) -> Result<Run> {
    let mut cmd = Command::new(argv.first().context("expected a command")?);
    cmd.args(&argv[1..]).current_dir(path);
    for variable in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_PREFIX",
    ] {
        cmd.env_remove(variable);
    }

    // Files avoid unread pipe buffers and make large stdout or stdin independent
    // of child process scheduling.
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    cmd.stdout(stdout.try_clone()?).stderr(stderr.try_clone()?);
    if let Some(data) = input {
        let mut stdin = tempfile::tempfile()?;
        stdin.write_all(data)?;
        stdin.rewind()?;
        cmd.stdin(stdin);
    } else {
        cmd.stdin(Stdio::null());
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .with_context(|| format!("could not run {argv:?}"))?;
    let Some(status) = child.wait_timeout(timeout)? else {
        #[cfg(unix)]
        {
            // The spawned child is the leader of its own process group.
            unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
        }
        let _ = child.kill();
        let _ = child.wait();
        bail!(
            "command timed out after {:.2}s: {argv:?}",
            timeout.as_secs_f64()
        );
    };
    let seconds = start.elapsed().as_secs_f64();
    stdout.rewind()?;
    stderr.rewind()?;
    let mut out = Vec::new();
    let mut err = Vec::new();
    stdout.read_to_end(&mut out)?;
    stderr.read_to_end(&mut err)?;
    Ok(Run {
        status,
        stdout: out,
        stderr: err,
        seconds,
    })
}

pub fn git(path: &Path, argv: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Vec<u8>> {
    let command: Args = ["git", "--literal-pathspecs"]
        .into_iter()
        .map(Into::into)
        .chain(argv.into_iter().map(|arg| arg.as_ref().to_owned()))
        .collect();
    Ok(run(path, &command, Duration::from_secs(120), None)?
        .require("git")?
        .stdout)
}

pub fn root(path: &Path) -> Result<PathBuf> {
    let out = git(path, ["rev-parse", "--show-toplevel"])?;
    Ok(PathBuf::from(os_path(out.strip_suffix(b"\n").unwrap_or(&out))?).canonicalize()?)
}

pub fn revision(root: &Path, reference: &str) -> Result<String> {
    let out = git(
        root,
        [
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{commit}}"),
        ],
    )?;
    Ok(String::from_utf8(out)?.trim().to_owned())
}

pub fn tracked(root: &Path) -> Result<Vec<PathBuf>> {
    let out = git(root, ["ls-files", "--cached", "-z"])?;
    let items = out.split(|b| *b == 0).filter(|s| !s.is_empty());
    let mut paths: Vec<PathBuf> = items
        .map(|s| os_path(s).map(PathBuf::from))
        .collect::<Result<_>>()?;
    paths.sort_unstable();
    paths.dedup();
    Ok(paths)
}

fn os_path(bytes: &[u8]) -> Result<OsString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(OsString::from_vec(bytes.to_vec()))
    }
    #[cfg(not(unix))]
    {
        Ok(String::from_utf8(bytes.to_vec())?.into())
    }
}

pub fn within(root: &Path, path: &Path) -> Result<PathBuf> {
    let full = root
        .join(path)
        .canonicalize()
        .with_context(|| format!("cannot resolve {}", path.display()))?;
    ensure!(
        full.starts_with(root),
        "path is outside the repository: {}",
        path.display()
    );
    Ok(full)
}

pub struct Snapshot<'a> {
    root: &'a Path,
    _temp: TempDir,
    pub path: PathBuf,
}

impl<'a> Snapshot<'a> {
    pub fn new(root: &'a Path, rev: &str) -> Result<Self> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("checkout");
        let hooks = temp.path().join("disabled-hooks");
        let hook_config = format!("core.hooksPath={}", hooks.display());
        git(
            root,
            [
                OsStr::new("-c"),
                OsStr::new(&hook_config),
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                path.as_os_str(),
                OsStr::new(rev),
            ],
        )?;
        let snapshot = Self {
            root,
            _temp: temp,
            path,
        };
        if snapshot.path.join(".gitmodules").is_file() {
            git(
                &snapshot.path,
                [
                    "-c",
                    &hook_config,
                    "submodule",
                    "update",
                    "--init",
                    "--recursive",
                ],
            )?;
        }
        Ok(snapshot)
    }
}

impl Drop for Snapshot<'_> {
    fn drop(&mut self) {
        if let Err(err) = git(
            self.root,
            [
                OsStr::new("worktree"),
                OsStr::new("remove"),
                OsStr::new("--force"),
                OsStr::new("--force"),
                self.path.as_os_str(),
            ],
        ) {
            eprintln!(
                "could not clean up worktree {}: {err:#}",
                self.path.display()
            );
        }
    }
}
