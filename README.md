# optimize-anything

**Find what slows your software down, remove what makes it bigger, and verify the change against a Git baseline.**

[![MIT license](https://img.shields.io/badge/license-MIT-74cdbf)](LICENSE)
[![Python 3.11+](https://img.shields.io/badge/python-3.11%2B-3d7680)](#install)
[![Tests](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml/badge.svg)](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml)

<img src="docs/assets/cover.webp" width="100%" alt="Optimize Anything. Teal light converges through a copper and graphite aperture.">

**[Install](#install) · [Quick start](#quick-start) · [Commands](#commands) · [Benchmarks](#benchmarks) · [Verification](#what-the-verification-covers)**

`optimize-anything` is an MIT-licensed CLI for performance profiling, dead code detection, and bundle size analysis. Profile a Python or Node.js workload, review cleanup candidates, and compare an optimization commit with its baseline in temporary Git worktrees. A single verification command can replay inputs, run your tests, measure wall time, and enforce a size budget.

## Install

You need Python 3.11+ and Git 2.28+. Node.js is only needed to profile JavaScript. The installed CLI uses the Python standard library.

```sh
pipx install 'git+https://github.com/deactivated0/optimize-anything.git'
```

To install from a local checkout:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install .
optimize-anything --version
```

## Quick start

Run these commands from a Git project. Use `optimize-anything --repo path/to/project …` to work on a different project.

### 1. Profile the workload and inspect the footprint

```sh
optimize-anything profile --runtime python -- app.py --input examples/catalog.json
optimize-anything profile --runtime node -- server-task.mjs
optimize-anything audit
optimize-anything size dist
```

`profile` ranks functions by self time. Python adds call counts and inclusive time. Node.js uses V8 CPU samples. `audit` reports private Python functions with no references found, plus dependency declarations worth reviewing. `size` reports bytes by file extension, the largest files, and byte-identical duplicates. Add `--tracked` to restrict a size scan to files known to Git.

### 2. Generate a test-checked cleanup patch

```sh
optimize-anything prune \
  --check 'python -m unittest discover -s tests' \
  --check-count 'Ran (\d+) tests?' \
  --patch /tmp/cleanup.patch

git apply --check /tmp/cleanup.patch
git apply /tmp/cleanup.patch
```

`prune` removes eligible private Python functions in batches. It divides any failing batch and retries the smaller sets. Successful removals are exported as a unified Git patch. Use `--id 'path/to/file.py::_function'` to select a specific candidate from `audit`, or repeat the flag to choose several. To reverse an applied patch before committing, run `git apply -R /tmp/cleanup.patch`.

### 3. Verify a performance change or build size reduction

Commit your proposed change, then compare the two revisions. The example requires a 5% wall-time reduction. Replace `HEAD~1` with your actual base ref when your optimization spans multiple commits.

```sh
optimize-anything gate HEAD~1 HEAD \
  --check 'python -m unittest discover -s tests' \
  --check-count 'Ran (\d+) tests?' \
  --run 'python app.py --input examples/catalog.json' --output-mode json \
  --min-speedup 5 --runs 11 --format markdown
```

Use `--prepare 'npm ci'` or a trusted project setup script when both checkouts need dependencies. To measure a build directory, use `--prepare 'python scripts/build.py' --size dist --min-bytes 1024`. Add repeatable `--compare` commands to verify additional datasets or edge cases. An optimization may be an algorithm change, a dependency removal, a build change, or a native extension written in Rust or C.

### 4. Replay function calls

Write one JSON object per line in `cases.jsonl`. Positional and keyword arguments are optional.

```jsonl
{"args": [[3, 3, 1, 2]]}
{"args": [[]], "kwargs": {"limit": 2}}
```

```sh
optimize-anything replay mymodule:deduplicate --cases cases.jsonl
```

Output records JSON-compatible return values and exception types and messages. Supply this command to `gate --compare` to replay the same cases on both revisions. Keep fixtures identical across the two commits. For an independent set of cases, repeat `--compare` with a second fixture file.

## Commands

| Command | Input | Result |
| --- | --- | --- |
| `profile` | Python script or module, or Node.js script | Hotspots ranked by self time |
| `audit` | Tracked source in the working tree | Python cleanup candidates and dependency review hints |
| `size` | Source tree, build directory, or a single file | Byte totals, largest files, and duplicate groups |
| `prune` | Git revision and test command | Test-checked cleanup patch |
| `replay` | Python callable and JSONL inputs | Recorded return values or exceptions |
| `gate` | Two committed Git revisions and a test command | Decision and optional runtime and size measurements |

Commands output JSON by default. `gate --format markdown` generates a report for a pull request. Exit codes are `0` for success, `1` for a rejected gate, and `2` for setup or command errors. Use `<command> --help` for the full syntax.

## Benchmarks

<img src="docs/assets/benchmarks.png" width="100%" alt="Catalog lookup improved from 675.8 milliseconds to 43.2 milliseconds. Asset bundle size fell from 1,152.2 KiB to 640.7 KiB.">

| Workload | Baseline | Optimized | Measured change |
| --- | ---: | ---: | ---: |
| Catalog lookup, 5,000 rows and 6,000 queries | 675.8 ms | 43.2 ms | **15.7×** faster median wall time |
| Asset bundle, 9 logical assets | 1,179,837 B | 656,071 B | **44.4%** smaller |

The catalog fixture replaces repeated scans with a dictionary index and checks first-match behavior for duplicate keys, missing lookups, and empty inputs. The bundle fixture stores duplicate asset bytes once and compares the content digest for all nine logical assets.

Measurements were taken on Linux x86-64 with Python 3.12.16 on an AMD EPYC 9V74. Timing includes process startup. The CLI alternated execution order across 11 measured pairs after 2 warmup pairs. Catalog output matched on every run. The baseline median absolute deviation was 3.5% of its median. The figures measure these two fixtures and depend on the workload and machine.

```sh
python benchmarks/run.py --runs 11 --warmups 2
```

See the [raw measurements](benchmarks/results.json), [catalog fixture](benchmarks/catalog.py), and [bundle fixture](benchmarks/package_assets.py). To regenerate the chart, install Matplotlib, run the benchmark with `--output benchmarks/results.json`, and run `python benchmarks/chart.py`.

## What the verification covers

- **Tests** must pass in both revisions. When `--check-count` is supplied, the tool also checks that the reported test count stays at least as high as the baseline.
- **Workload output** is compared byte for byte by default. JSON mode compares values and ignores whitespace and object key order. The gate checks every timed run against the baseline output.
- **Runtime** is measured with paired, alternating runs. Speedup is the ratio of median wall times. The acceptance threshold uses the median of paired percentage reductions.
- **Footprint** sums regular file bytes under the requested path. Duplicate detection is a review aid because files with matching contents may still serve different paths.
- **Cleanup** covers eligible module-level private Python functions. Decorators, annotations, reference matches, and detected dynamic dispatch restrict automatic edits. Dependency findings require review because distribution and import names can differ. The tests and inputs you supply determine which behaviors are exercised.

The project is tested on Linux. Commands run with your permissions. Git worktrees isolate tracked files, while filesystem, network, and external services follow the commands you provide.

## License

[MIT](LICENSE)
