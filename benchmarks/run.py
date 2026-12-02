"""Build fresh Git fixtures and run the public CLI against them."""

import argparse
import json
from pathlib import Path
import platform
import shlex
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
CHECKS = """\
import unittest
from catalog import fixture, indexed, reference

class CatalogTests(unittest.TestCase):
    def test_edges(self):
        for function in (reference, indexed):
            self.assertEqual(function([], [0]), [None])
            self.assertEqual(function([(0, 12), (0, 25)], [1, 0]), [None, 12])

    def test_seeded_replay(self):
        for seed in range(12):
            items, queries = fixture(70, 200, seed)
            self.assertEqual(indexed(items, queries), reference(items, queries))

if __name__ == "__main__":
    unittest.main()
"""


def run(argv, root):
    return subprocess.run(argv, cwd=root, check=True, stdout=subprocess.PIPE, text=True).stdout


def python(*args):
    return shlex.join([sys.executable, *args])


def measure(root, runs, warmups):
    for source in ("catalog.py", "package_assets.py"):
        (root / source).write_bytes((HERE / source).read_bytes())
    (root / "test_fixture.py").write_text(CHECKS, encoding="utf-8")
    run(["git", "init", "-q", "-b", "main"], root)
    run(["git", "config", "user.name", "Benchmark"], root)
    run(["git", "config", "user.email", "benchmark@example.invalid"], root)
    run(["git", "add", "."], root)
    run(["git", "commit", "-qm", "Baseline fixtures"], root)
    for filename, before, after in [
        ("catalog.py", "    main(reference)", "    main(indexed)"),
        ("package_assets.py", "        build(False)", "        build(True)"),
    ]:
        path = root / filename
        text = path.read_text(encoding="utf-8")
        if text.count(before) != 1:
            raise RuntimeError(f"Fixture toggle missing or ambiguous in {filename}")
        path.write_text(text.replace(before, after), encoding="utf-8")
    run(["git", "commit", "-qam", "Index catalog and deduplicate assets"], root)

    common = [
        sys.executable, "-m", "optimize_anything", "gate", "HEAD~1", "HEAD",
        "--check", python("test_fixture.py"), "--check-count", r"Ran (\d+) tests?", "--output-mode", "json",
    ]
    performance = json.loads(run([
        *common, "--run", python("catalog.py"), "--runs", str(runs), "--warmup", str(warmups),
        "--compare", python("catalog.py", "--seed", "9", "--items", "700", "--lookups", "1000"),
        "--compare", python("catalog.py", "--items", "0", "--lookups", "5"),
    ], root))
    footprint = json.loads(run([
        *common, "--prepare", python("package_assets.py", "build"),
        "--compare", python("package_assets.py"), "--size", "dist",
    ], root))
    return {"catalog": performance, "bundle": footprint}


def cpu_name():
    if platform.system() == "Linux":
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                return line.partition(":")[2].strip()
    return platform.processor() or platform.machine()


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--runs", type=int, default=11)
    cli.add_argument("--warmups", type=int, default=2)
    cli.add_argument("--output", type=Path)
    options = cli.parse_args()
    with tempfile.TemporaryDirectory(prefix="optimization-fixtures-") as directory:
        results = measure(Path(directory), options.runs, options.warmups)
    data = {
        "environment": {"cpu": cpu_name(), "system": platform.system(), "architecture": platform.machine(), "python": platform.python_version()},
        **results,
    }
    text = json.dumps(data, indent=2) + "\n"
    if options.output:
        options.output.write_text(text, encoding="utf-8")
    else:
        print(text, end="")


if __name__ == "__main__":
    main()
