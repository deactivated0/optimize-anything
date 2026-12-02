"""CLI entry point."""

import argparse
import json
import math
from pathlib import Path
import re
import shlex
import sys

from . import __version__
from .discover import audit, size_summary
from .profile import profile
from .replay import replay
from .report import markdown
from .verify import gate, prune
from .workspace import OptimizeError, repo_root, revision


def argv(value):
    try:
        result = shlex.split(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(str(exc)) from exc
    if not result:
        raise argparse.ArgumentTypeError("expected a command")
    return result


def count_regex(value):
    try:
        pattern = re.compile(value)
    except re.error as exc:
        raise argparse.ArgumentTypeError(str(exc)) from exc
    if pattern.groups < 1:
        raise argparse.ArgumentTypeError("expected capture group 1 for the test count")
    return pattern


def bounded(converter, low, high):
    def parse(value):
        try:
            number = converter(value)
        except ValueError as exc:
            raise argparse.ArgumentTypeError(f"expected a number from {low} to {high}") from exc
        if not math.isfinite(number) or not low <= number <= high:
            raise argparse.ArgumentTypeError(f"expected a number from {low} to {high}")
        return number
    return parse


def timeout_option(command):
    command.add_argument("--timeout", type=bounded(float, 0.01, 86400), default=300, help="per command timeout in seconds")


def check_options(command):
    command.add_argument("--prepare", type=argv, help="setting up each isolated checkout")
    command.add_argument("--check", required=True, type=argv, help="test command, passed directly to the executable")
    command.add_argument("--check-count", type=count_regex, help="regular expression with the total in capture group 1")
    timeout_option(command)


def parser():
    app = argparse.ArgumentParser(prog="optimize-anything", description="Profile software, reduce bloat, and verify optimization changes.")
    app.add_argument("--version", action="version", version=__version__)
    app.add_argument("--repo", type=Path, default=Path.cwd(), help="path within the Git repository (default: current directory)")
    commands = app.add_subparsers(dest="command", required=True)
    commands.add_parser("audit", help="report private Python functions and dependency review hints")
    weigh = commands.add_parser("size", help="show file sizes and byte-identical duplicates")
    weigh.add_argument("path", nargs="?", default=".", help="path relative to the Git root")
    weigh.add_argument("--tracked", action="store_true", help="weigh only tracked files")

    prof = commands.add_parser("profile", help="rank Python or Node.js hotspots by self time")
    prof.add_argument("--runtime", choices=["python", "node"], required=True)
    prof.add_argument("--top", type=bounded(int, 1, 10000), default=20)
    timeout_option(prof)
    prof.add_argument("workload", nargs=argparse.REMAINDER, help="script and arguments after --")

    replay_cli = commands.add_parser("replay", help="run JSONL cases against a Python function")
    replay_cli.add_argument("target", help="module:function")
    replay_cli.add_argument("--cases", required=True, help="JSONL path relative to the Git root")

    gate_cli = commands.add_parser("gate", help="compare two Git revisions in isolated checkouts")
    gate_cli.add_argument("baseline")
    gate_cli.add_argument("candidate")
    check_options(gate_cli)
    gate_cli.add_argument("--compare", type=argv, action="append", default=[], help="additional command whose stdout must match, repeatable")
    gate_cli.add_argument("--run", type=argv, help="workload command to time and compare")
    gate_cli.add_argument("--output-mode", choices=["bytes", "json"], default="bytes")
    gate_cli.add_argument("--size", help="file or build directory to weigh in each revision")
    gate_cli.add_argument("--min-speedup", type=bounded(float, 0, 100), metavar="PERCENT", help="minimum paired wall-time reduction")
    gate_cli.add_argument("--min-bytes", type=bounded(int, 0, 2**63 - 1), help="minimum bytes saved")
    gate_cli.add_argument("--runs", type=bounded(int, 3, 1000), default=9, help="number of timed pairs")
    gate_cli.add_argument("--warmup", type=bounded(int, 0, 100), default=2, help="number of warmup pairs")
    gate_cli.add_argument("--format", choices=["json", "markdown"], default="json")

    cut = commands.add_parser("prune", help="export a validated patch for unused private Python functions")
    cut.add_argument("--base", default="HEAD")
    cut.add_argument("--id", dest="ids", action="append", default=[], help="candidate identifier from audit (repeatable)")
    cut.add_argument("--limit", type=bounded(int, 1, 10000), default=30, help="maximum automatically selected candidates")
    cut.add_argument("--batch-size", type=bounded(int, 1, 1000), default=12)
    cut.add_argument("--patch", type=Path, required=True, help="output patch file, created only after a successful trial")
    check_options(cut)
    return app


def main(arguments=None):
    app = parser()
    options = app.parse_args(arguments)
    if options.command == "gate":
        if options.min_speedup is not None and not options.run:
            app.error("--min-speedup requires --run")
        if options.min_bytes is not None and options.size is None:
            app.error("--min-bytes requires --size")
    if options.command == "profile":
        if options.workload[:1] == ["--"]:
            options.workload = options.workload[1:]
        if not options.workload:
            app.error("profile needs a script or module after --")
    try:
        root = repo_root(options.repo)
        if options.command == "audit":
            result = audit(root)
        elif options.command == "size":
            result = size_summary(root, options.path, git_only=options.tracked)
        elif options.command == "profile":
            result = profile(root, options.runtime, options.workload, options.timeout, options.top)
        elif options.command == "replay":
            result = replay(root, options.target, options.cases)
        elif options.command == "prune":
            target = options.patch.resolve()
            if not target.parent.is_dir():
                raise OptimizeError(f"Patch directory does not exist: {target.parent}")
            result = prune(root, revision(root, options.base), options)
        else:
            result = gate(root, revision(root, options.baseline), revision(root, options.candidate), options)
        if options.command == "gate" and options.format == "markdown":
            print(markdown(result))
        else:
            print(json.dumps(result, indent=2, allow_nan=False))
        return int(options.command == "gate" and not result["accepted"])
    except (OptimizeError, OSError, ValueError, SyntaxError) as exc:
        print(f"optimize-anything: {exc}", file=sys.stderr)
        return 2
    except KeyboardInterrupt:
        return 130
