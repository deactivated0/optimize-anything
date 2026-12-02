"""Exercise the public CLI in disposable Git projects."""

import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest


SOURCE = Path(__file__).resolve().parents[1] / "src"
PYTHON = shlex.quote(sys.executable)


class RepositoryTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.directory = Path(directory.name)
        self.root = self.directory / "repo"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Tests")
        self.git("config", "user.email", "tests@example.invalid")

    def write(self, path, contents):
        destination = self.root / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        if isinstance(contents, bytes):
            destination.write_bytes(contents)
        else:
            destination.write_text(contents, encoding="utf-8")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, capture_output=True, text=True, check=True).stdout

    def commit(self):
        self.git("add", ".")
        self.git("commit", "-qm", "fixture")
        return self.git("rev-parse", "HEAD").strip()

    def cli(self, *args, status=0):
        env = os.environ | {"PYTHONPATH": str(SOURCE)}
        output = subprocess.run([sys.executable, "-m", "optimize_anything", *args], cwd=self.root, env=env, capture_output=True, text=True)
        self.assertEqual(output.returncode, status, output.stdout + output.stderr)
        return json.loads(output.stdout) if status != 2 else output.stderr

    def assert_only_original_checkout(self):
        self.assertEqual(self.git("worktree", "list", "--porcelain").count("worktree "), 1)

    def test_prune_bisects_failing_batches_and_never_edits_checkout(self):
        source = "def _cold():\n    return 0\n\ndef _required():\n    return 1\n"
        self.write("app.py", source)
        self.write("tests/run.py", "import sys\nsys.path.insert(0, '.')\nimport app\nassert '_re' + 'quired' in dir(app)\nprint('Ran 1 test')\n")
        self.commit()
        patch = self.directory / "proposal.patch"
        options = ("prune", "--check", f"{PYTHON} tests/run.py", "--check-count", r"Ran (\d+) test", "--patch", str(patch))
        result = self.cli(*options)
        self.assertEqual(result["accepted"], ["app.py::_cold"])
        self.assertIn("app.py::_required", result["rejected"])
        self.assertEqual(result["baseline_test_count"], 1)
        self.assertEqual((self.root / "app.py").read_text(), source)
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.git("apply", "--check", str(patch))
        self.git("apply", str(patch))
        self.assertNotIn("_cold", (self.root / "app.py").read_text())
        self.git("apply", "-R", str(patch))
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.assertIn("Patch already exists", self.cli(*options, status=2))
        self.assert_only_original_checkout()

    def test_audit_protects_definitions_with_runtime_effects_or_refs(self):
        self.write("app.py", """
def marker(fn):
    return fn
@marker
def _decorated(): pass
def _default(value=marker(2)): pass
def _annotation(x: marker(3)): pass
def _referenced(): return 4
def _only_in_fstring(): return 5
def _private(value=-1): return value
stuff = f"{_only_in_fstring()} {_referenced()}"
""".lstrip())
        self.write("tests/test_utils.py", "def _test_helper(): pass\n")
        self.write("pyproject.toml", '[project]\ndependencies = ["python-dateutil", "unused_pkg"]\n')
        self.write("deps.py", "import dateutil\n")
        self.commit()
        report = self.cli("audit")
        self.assertEqual([item["id"] for item in report["private_functions"]], ["app.py::_private"])
        self.assertTrue(report["private_functions"][0]["auto_eligible"])
        self.assertEqual(report["dependency_review"], ["python-dateutil", "unused_pkg"])

    def test_audit_disables_auto_edits_with_dynamic_dispatch(self):
        self.write("app.py", "def _private(): pass\n")
        self.write("__init__.py", "def __getattr__(name): return globals()[name]\n")
        self.commit()
        row = self.cli("audit")["private_functions"][0]
        self.assertFalse(row["auto_eligible"])

    def test_pruning_preserves_non_ascii_and_crlf(self):
        self.write("app.py", "# coding: latin-1\r\ncaption = 'café'\r\ndef _cold():\r\n    return 1\r\n".encode("latin-1"))
        self.write(".gitattributes", "*.py -text\n")
        self.write("check.py", "print('passed')\n")
        self.commit()
        patch = self.directory / "proposal.patch"
        result = self.cli("prune", "--check", f"{PYTHON} check.py", "--patch", str(patch))
        self.assertEqual(result["accepted"], ["app.py::_cold"])
        self.git("apply", str(patch))
        self.assertEqual((self.root / "app.py").read_bytes(), "# coding: latin-1\r\ncaption = 'café'\r\n".encode("latin-1"))

    def test_gate_compares_json_timing_size_and_test_count(self):
        self.write("check.py", "print('Ran 2 tests')\n")
        self.write("app.py", "import time\ntime.sleep(0.16)\nprint('{\"a\": 1, \"b\": 2}')\n")
        self.write("assets/blob.bin", b"a" * 200)
        base = self.commit()
        self.write("app.py", "print('{\"b\": 2, \"a\": 1}')\n")
        self.write("assets/blob.bin", b"a" * 100)
        candidate = self.commit()
        base_options = ("gate", base, candidate, "--check", f"{PYTHON} check.py", "--check-count", r"Ran (\d+) tests")
        result = self.cli(*base_options, "--run", f"{PYTHON} app.py", "--runs", "3", "--warmup", "0",
                          "--min-speedup", "30", "--output-mode", "json", "--size", "assets", "--min-bytes", "50")
        self.assertTrue(result["accepted"])
        self.assertEqual(result["test_count"], {"baseline": 2, "candidate": 2})
        self.assertEqual(result["size"]["bytes_saved"], 100)
        self.assertEqual(len(result["benchmarks"]["samples_seconds"]["baseline"]), 3)
        self.assertIn("stdout differs", self.cli(*base_options, "--compare", f"{PYTHON} app.py", status=1)["reason"])
        self.write("check.py", "print('Ran 1 tests')\n")
        fewer = self.commit()
        result = self.cli("gate", base, fewer, "--check", f"{PYTHON} check.py", "--check-count", r"Ran (\d+) tests", status=1)
        self.assertIn("fell from 2 to 1", result["reason"])
        self.assert_only_original_checkout()

    def test_replay_compares_returns_and_exceptions(self):
        self.write("app.py", "def divide(left, right): return left / right\n")
        self.write("cases.jsonl", '{"args":[6,3]}\n{"args":[1],"kwargs":{"right":0}}\n')
        base = self.commit()
        result = self.cli("replay", "app:divide", "--cases", "cases.jsonl")
        self.assertEqual(result["outcomes"][0], {"return": 2.0})
        self.assertEqual(result["outcomes"][1]["exception"], "builtins.ZeroDivisionError")
        self.write("app.py", "def divide(left, right): return 2.0 if right else 0\n")
        candidate = self.commit()
        gate = self.cli("gate", base, candidate, "--check", f"{PYTHON} -c pass", "--output-mode", "json",
                        "--compare", f"{PYTHON} -m optimize_anything replay app:divide --cases cases.jsonl", status=1)
        self.assertIn("stdout differs", gate["reason"])

    def test_size_counts_only_identical_bytes_as_duplicates(self):
        self.write("assets/a.dat", b"1234")
        self.write("assets/b.dat", b"1234")
        self.write("assets/c.dat", b"5678")
        self.commit()
        self.write("assets/build.dat", b"123456")
        report = self.cli("size", "assets", "--tracked")
        self.assertEqual(report["bytes"], 12)
        self.assertEqual(report["duplicates"], [{"files": ["assets/a.dat", "assets/b.dat"], "potential_bytes": 4}])
        self.assertEqual(self.cli("size", "assets")["bytes"], 18)
        self.assertIn("outside", self.cli("size", "../", status=2))

    def test_python_profiler_ranks_script_functions(self):
        self.write("app.py", "def work():\n    return sum(i*i for i in range(5000))\nwork()\n")
        profile = self.cli("profile", "--runtime", "python", "--", "app.py")
        self.assertTrue(any(row["function"] == "work" and row["file"] == "app.py" for row in profile["hotspots"]))

    @unittest.skipUnless(shutil.which("node"), "Node.js is optional")
    def test_node_profiler_ranks_sampled_functions(self):
        self.write("app.js", "function busy() { const stop = Date.now() + 160; while (Date.now() < stop) {} }\nbusy();\n")
        profile = self.cli("profile", "--runtime", "node", "--", "app.js")
        self.assertTrue(any(row["function"] == "busy" for row in profile["hotspots"]))
