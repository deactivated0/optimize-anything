"""Command execution and isolated Git snapshots."""

from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
import os
import shlex
import signal
import subprocess
import tempfile
import time


class OptimizeError(Exception):
    """An actionable command or workspace failure."""


@dataclass
class Execution:
    code: int
    stdout: bytes
    stderr: bytes
    seconds: float

    @property
    def diagnostic(self):
        return (self.stderr + b"\n" + self.stdout).decode(errors="replace").strip()[-2500:]


def execute(argv, cwd, timeout, *, input_data=None):
    start = time.perf_counter()
    try:
        with subprocess.Popen(
            argv, cwd=cwd, stdin=subprocess.PIPE if input_data is not None else subprocess.DEVNULL,
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=os.name == "posix",
        ) as process:
            try:
                stdout, stderr = process.communicate(input_data, timeout=timeout)
            except (subprocess.TimeoutExpired, KeyboardInterrupt) as exc:
                try:
                    if os.name == "posix":
                        os.killpg(process.pid, signal.SIGKILL)
                    else:
                        process.kill()
                except ProcessLookupError:
                    pass
                process.communicate()
                if isinstance(exc, KeyboardInterrupt):
                    raise
                raise OptimizeError(f"Timed out after {timeout:g}s: {shlex.join(argv)}") from None
    except OSError as exc:
        raise OptimizeError(f"Could not run {shlex.join(argv)}: {exc}") from exc
    return Execution(process.returncode, stdout, stderr, time.perf_counter() - start)


def require(result, label):
    if result.code:
        raise OptimizeError(f"{label} exited with status {result.code}\n{result.diagnostic}".rstrip())
    return result


def git(root, *args):
    argv = ["git", "--literal-pathspecs", *args]
    return require(execute(argv, root, 120), shlex.join(argv)).stdout


def repo_root(path):
    return Path(os.fsdecode(git(path, "rev-parse", "--show-toplevel").rstrip(b"\n"))).resolve()


def revision(root, ref):
    return git(root, "rev-parse", "--verify", "--end-of-options", f"{ref}^{{commit}}").decode().strip()


def tracked(root):
    raw = git(root, "ls-files", "--cached", "-z")
    return sorted({Path(os.fsdecode(name)) for name in raw.split(b"\0") if name})


def within(root, path):
    result = (root / path).resolve()
    if not result.is_relative_to(root):
        raise OptimizeError(f"Path is outside the repository: {path}")
    return result


@contextmanager
def snapshot(root, commit):
    with tempfile.TemporaryDirectory(prefix="optimize-anything-") as directory:
        path = Path(directory) / "checkout"
        git(root, "-c", "core.hooksPath=/dev/null", "worktree", "add", "--quiet", "--detach", str(path), commit)
        try:
            if (path / ".gitmodules").is_file():
                git(path, "-c", "core.hooksPath=/dev/null", "submodule", "update", "--init", "--recursive")
            yield path
        finally:
            git(root, "worktree", "remove", "--force", "--force", str(path))
