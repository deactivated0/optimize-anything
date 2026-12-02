#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Repo(TempDir);

impl Repo {
    fn new() -> Self {
        let repo = Self(tempfile::tempdir().unwrap());
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["config", "user.name", "Tests"]);
        repo.git(&["config", "user.email", "tests@example.invalid"]);
        repo
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, file: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(self.path())
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn commit(&self) {
        self.git(&["add", "."]);
        self.git(&["commit", "-qm", "test fixture"]);
    }

    fn run(&self, args: &[&str], code: i32) -> Output {
        let out = Command::new(env!("CARGO_BIN_EXE_optimize-anything"))
            .args(args)
            .current_dir(self.path())
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(code),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn json(&self, args: &[&str], code: i32) -> Value {
        serde_json::from_slice(&self.run(args, code).stdout).unwrap()
    }

    fn assert_single_worktree(&self) {
        assert_eq!(
            self.git(&["worktree", "list", "--porcelain"])
                .matches("worktree ")
                .count(),
            1
        );
    }
}

#[test]
fn gate_compares_precise_json_benchmarks_and_size() {
    let repo = Repo::new();
    repo.write("test.sh", "echo 'Ran 2 tests'\n");
    repo.write(
        "work.sh",
        "sleep 0.10\necho '{\"a\": 1.0, \"b\": 9007199254740993}'\n",
    );
    repo.write("assets/payload", [0; 200]);
    repo.commit();
    repo.write("work.sh", "echo '{\"b\": 9007199254740993, \"a\": 1}'\n");
    repo.write("assets/payload", [0; 100]);
    repo.commit();
    let result = repo.json(
        &[
            "gate",
            "HEAD~1",
            "HEAD",
            "--check",
            "sh test.sh",
            "--check-count",
            r"Ran (\d+) tests",
            "--run",
            "sh work.sh",
            "--runs",
            "3",
            "--warmup",
            "0",
            "--output-mode",
            "json",
            "--min-speedup",
            "20",
            "--size",
            "assets",
            "--min-bytes",
            "50",
        ],
        0,
    );
    assert_eq!(result["accepted"], true);
    assert_eq!(result["size"]["bytes_saved"], 100);
    assert_eq!(result["benchmarks"]["pairs_improved"], 3);
    let raw = repo.json(
        &[
            "gate",
            "HEAD~1",
            "HEAD",
            "--check",
            "sh test.sh",
            "--compare",
            "sh work.sh",
        ],
        1,
    );
    assert_eq!(raw["reason"], "workload stdout differs from the baseline");
    repo.write("work.sh", "echo '{\"b\": 9007199254740992, \"a\": 1}'\n");
    repo.commit();
    let wrong = repo.json(
        &[
            "gate",
            "HEAD~1",
            "HEAD",
            "--check",
            "sh test.sh",
            "--compare",
            "sh work.sh",
            "--output-mode",
            "json",
        ],
        1,
    );
    assert_eq!(wrong["accepted"], false);
    repo.assert_single_worktree();
}

#[test]
fn gate_rejects_a_lower_test_count() {
    let repo = Repo::new();
    repo.write("test.sh", "echo 'Ran 2 tests'\n");
    repo.commit();
    repo.write("test.sh", "echo 'Ran 1 test'\n");
    repo.commit();
    let result = repo.json(
        &[
            "gate",
            "HEAD~1",
            "HEAD",
            "--check",
            "sh test.sh",
            "--check-count",
            r"Ran (\d+) tests?",
        ],
        1,
    );
    assert!(
        result["reason"]
            .as_str()
            .unwrap()
            .contains("fell from 2 to 1")
    );
    repo.assert_single_worktree();
}

#[test]
fn prune_isolates_unsafe_removals_and_creates_reversible_patch() {
    let repo = Repo::new();
    let original = "fn unused() {\n    let _ = 4;\n}\n\nfn needed() {}\n\nfn main() {}\n";
    let source = repo.write("app.rs", original);
    repo.write(
        "tests/check.sh",
        "key=nee\nsuffix=ded\ngrep -q \"$key$suffix\" app.rs && echo 'Ran 1 test'\n",
    );
    repo.commit();
    let patch = repo.path().join("proposal.patch");
    let proposal = repo.json(
        &[
            "prune",
            "--check",
            "sh tests/check.sh",
            "--check-count",
            r"Ran (\d+) test",
            "--patch",
            patch.to_str().unwrap(),
        ],
        0,
    );
    assert_eq!(proposal["accepted"], serde_json::json!(["app.rs::unused"]));
    assert!(proposal["rejected"]["app.rs::needed"].is_string());
    assert_eq!(fs::read_to_string(&source).unwrap(), original);
    repo.git(&["apply", "--check", patch.to_str().unwrap()]);
    repo.git(&["apply", patch.to_str().unwrap()]);
    assert!(!fs::read_to_string(&source).unwrap().contains("fn unused"));
    repo.git(&["apply", "-R", patch.to_str().unwrap()]);
    assert_eq!(fs::read_to_string(source).unwrap(), original);
    repo.assert_single_worktree();
}

#[test]
fn size_detects_equal_content_and_ignores_symlinks() {
    use std::os::unix::fs::symlink;
    let repo = Repo::new();
    let original = repo.write("dist/first.bin", "abcd");
    repo.write("dist/second.bin", "abcd");
    repo.write("dist/third.bin", "1234");
    symlink(original, repo.path().join("dist/link.bin")).unwrap();
    repo.commit();
    let summary = repo.json(&["size", "dist", "--tracked"], 0);
    assert_eq!(summary["bytes"], 12);
    assert_eq!(summary["duplicates"][0]["potential_bytes"], 4);
    assert_eq!(
        summary["duplicates"][0]["files"].as_array().unwrap().len(),
        2
    );
    repo.run(&["size", ".."], 2);
}

#[test]
fn replay_reports_success_values_and_failures() {
    let repo = Repo::new();
    repo.write("cases.jsonl", "{\"n\":1}\n\n{\"n\":2}\n");
    repo.write("harness.sh", "read -r data\ncase \"$data\" in *2*) echo bad >&2; exit 7;; esac\nprintf '%s\\n' \"$data\"\n");
    let result = repo.json(
        &["replay", "--run", "sh harness.sh", "--cases", "cases.jsonl"],
        0,
    );
    assert_eq!(result["outcomes"][0]["return"]["n"], 1);
    assert_eq!(result["outcomes"][1]["exit_code"], 7);
    assert_eq!(result["outcomes"][1]["stderr"], "bad\n");
}

#[test]
fn audit_keeps_python_annotations_and_reported_dependencies() {
    let repo = Repo::new();
    repo.write("app.py", "from foo import hot\n\ndef _plain():\n    pass\n\ndef _annotated(n: int):\n    pass\n\ndef _default(n=1):\n    pass\n\ndef _used():\n    return 1\n\na = f'{_used()}'\n");
    repo.write(
        "pyproject.toml",
        "[project]\ndependencies = ['foo', 'bar']\n",
    );
    repo.commit();
    let result = repo.json(&["audit"], 0);
    assert_eq!(result["private_functions"].as_array().unwrap().len(), 1);
    assert_eq!(result["private_functions"][0]["id"], "app.py::_plain");
    assert_eq!(result["private_functions"][0]["auto_eligible"], true);
    assert_eq!(result["dependency_review"], serde_json::json!(["bar"]));
}
