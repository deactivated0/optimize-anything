# optimize-anything

**A Rust CLI that cuts dead code, measures what shrank, and verifies performance changes.**

[![MIT license](https://img.shields.io/badge/license-MIT-92704d)](LICENSE)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-81462c)](#install)
[![Tests](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml/badge.svg)](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml)

<img src="docs/assets/cover.webp" width="100%" alt="Sepia woodblock of a bookbinder’s paper shear trimming a stack of printed pages.">

**[Install](#install) · [Agent skill](#agent-skill) · [Usage](#usage) · [Benchmarks](#benchmarks) · [Verification](#what-verification-covers)**

Use `audit` to find unused Rust and Python functions, then use `prune` to remove eligible code in temporary Git worktrees. Only removals that pass your tests make it into the patch. Use `size` to inspect large files and duplicates, and `gate` to verify output parity, runtime, and size budgets across revisions.

## Install

Build with Rust 1.85 or later, a C toolchain for linking and compiling the parser dependencies, and Git 2.28 or later.

```sh
cargo install --locked --git https://github.com/deactivated0/optimize-anything.git --bin optimize-anything
optimize-anything --version
```

From a local checkout, run `cargo install --locked --path . --bin optimize-anything`.

## Agent skill

The [`optimize-anything` skill](.agents/skills/optimize-anything/SKILL.md) guides an agent through profiling a real workload, reviewing a cleanup patch, and verifying the candidate against a Git baseline. Codex and OpenCode can discover it in this checkout. To use it from another project, copy the `optimize-anything` skill directory into that project's `.agents/skills/` and make the CLI available on `PATH`.

Try “Use the optimize-anything skill to find unused functions and verify a cleanup patch with my existing tests.”

## Usage

Run from a Git worktree or pass `--repo path/to/project`.

### Inspect runtime and size

```sh
optimize-anything profile --runtime python -- app.py --input demo.json
optimize-anything profile --runtime node -- server-task.mjs
optimize-anything audit
optimize-anything size dist
```

`profile` ranks functions by self time. Python uses the target interpreter's cProfile and includes call counts and inclusive time. Node.js uses V8 CPU samples. `--executable` selects another interpreter or runtime binary. `audit` examines tracked Rust and Python source for eligible private functions and flags Python dependency declarations for review. `size` reports total bytes, largest files, and duplicate content. Add `--tracked` to weigh Git-tracked files only.

### Export a cleanup patch

```sh
optimize-anything prune --check 'cargo test --locked' --patch /tmp/cleanup.patch
git apply --check /tmp/cleanup.patch
git apply /tmp/cleanup.patch
```

`prune` tests private function removals in temporary Git worktrees. It splits failing batches and exports the accepted edits as a patch. Pass `--id 'src/lib.rs::unused_function'` to select an audit result. Reverse an applied patch with `git apply -R /tmp/cleanup.patch`.

### Verify a proposed optimization

```sh
optimize-anything gate HEAD~1 HEAD \
  --prepare 'cargo build --release --locked' \
  --check 'cargo test --locked' \
  --run './target/release/my-app --input demo.json' \
  --output-mode json --min-speedup 5 --runs 11 --format markdown
```

Use the baseline ref for your change. `--min-speedup` is the minimum paired percentage reduction in wall time. Add `--size dist --min-bytes 1024` to require a smaller build. Repeat `--compare` for additional workloads or edge cases. `gate` returns `0` on acceptance, `1` on rejection, and `2` for setup or execution errors.

### Replay inputs across revisions

```sh
optimize-anything replay --run './target/release/my-harness' --cases cases.jsonl
```

Write one input JSON value per line. The harness reads one value from stdin and prints one JSON value to stdout. Each case runs in a fresh process. Replay reports return values or exit codes and stderr for failed cases. Pass the replay command to `gate --compare` with `--output-mode json` to compare two revisions. This command-based harness can be written in any language.

## Benchmarks

### Bloated catalog across nine toolchains

<img src="docs/assets/polyglot-benchmark.svg" width="100%" alt="Before and after wall time and source size for all nine toolchains.">

| **Toolchain** | **Time before** | **Time after** | **Speedup** | **File measured** | **Size before** | **Size after** |
| ------------- | --------------- | -------------- | ----------- | ----------------- | --------------- | -------------- |
| PHP | 1534.89 ms | 18.80 ms | **81.66×** | `catalog.php` source | 51,796 B | 756 B |
| C | 41.66 ms | 1.35 ms | **30.88×** | `catalog.c` source | 49,566 B | 886 B |
| Rust | 30.16 ms | 1.79 ms | **16.86×** | `catalog.rs` source | 48,912 B | 792 B |
| Python | 3707.43 ms | 22.56 ms | **164.35×** | `catalog.py` source | 45,941 B | 821 B |
| Fortran | 45.86 ms | 1.91 ms | **23.95×** | `catalog.f90` source | 67,666 B | 986 B |
| Go | 114.47 ms | 2.09 ms | **54.87×** | `catalog.go` source | 46,410 B | 650 B |
| TypeScript (Bun) | 96.06 ms | 7.06 ms | **13.61×** | `catalog.ts` source | 49,446 B | 766 B |
| Zig | 79.24 ms | 0.55 ms | **144.67×** | `catalog.zig` source | 52,662 B | 1,022 B |
| Goose | 44.38 ms | 1.46 ms | **30.37×** | `catalog.goose` source | 50,038 B | 838 B |

Every toolchain runs the same 14,000 queries over 10,000 catalog rows. The runner generates a baseline that scans the catalog for each query and contains 40 unused legacy routines. It generates a candidate with the legacy routines removed and the indexed lookup enabled. Every timed run and warmup matches a checksum computed independently from the fixtures.

Timings are median process wall times across nine alternating pairs after two warmup pairs on Linux x86-64 with an AMD EPYC 9V74. They include process startup and any compilation performed by the runtime. Ahead-of-time builds are outside the timed runs. The size columns measure source bytes, including whitespace, for each generated file. The [raw run](benchmarks/polyglot-results.json) includes versions, timing samples, source line counts, and executable or script sizes.

Run the benchmark and export the exact before and after sources to inspect or rerun them. Add `--only rust,c` to select a subset.

```sh
cargo run --locked --release --bin bench-suite -- \
  --bloated --runs 9 --warmups 2 \
  --output benchmarks/polyglot-results.json \
  --chart docs/assets/polyglot-benchmark.svg \
  --sources target/polyglot-sources
```

Install the runners you want on your path. The full matrix uses `php`, `gcc`, `rustc`, `python3`, `gfortran`, `go`, `bun`, `zig`, and the Goose language compiler `goose`. See the raw run for tested versions.

### Shrinking a bloated Rust source file

This separate experiment runs `prune` on a [2,577-line Rust catalog](benchmarks/fixtures/bloated-catalog/catalog.rs). It removes 40 unused functions and cuts the file from 83,042 B to 2,026 B and 97 lines. The live baseline clones and scans the catalog for each query.

A separate hash index brings median wall time from 389.32 ms to 3.01 ms across 30,000 queries over 24,000 rows. Both changes passed all five tests and output checks, including missing keys, duplicate IDs, and empty input. [Chart](docs/assets/shrink-benchmark.svg)

The measurement used 11 timed pairs after two warmup pairs on Linux x86-64, with Rust 1.100.1 on an AMD EPYC 9V74. Run the benchmark to reproduce the measurements and regenerate the chart.

```sh
cargo build --locked --release --bin optimize-anything --bin bench-shrink
./target/release/bench-shrink \
  --output benchmarks/shrink-results.json \
  --chart docs/assets/shrink-benchmark.svg
```

[Fixture tests](benchmarks/fixtures/bloated-catalog/checks.rs) · [Raw cleanup and timing results](benchmarks/shrink-results.json)

## What verification covers

| Check | How it works |
| --- | --- |
| Tests | Runs your test command in both worktrees. Optionally uses `--check-count` with a regex to require at least as many reported tests. |
| Output | Checks every workload sample against baseline stdout. JSON mode compares values independently of whitespace and object key order. |
| Timing | Alternates baseline-first and candidate-first pairs and reports the medians, median paired reduction, and baseline variation. |
| Footprint | Sums regular file bytes under the requested path. Duplicate analysis hashes matching-size candidates. |
| Cleanup | Uses parsed Rust and Python definitions and repository-wide reference checks. Tests, visibility, attributes, and dynamic dispatch limit eligibility. |

Subprocesses run with your permissions. Git worktrees isolate checked-out files. The test and fixture coverage you provide determines which behaviors are checked.

## License

[MIT](LICENSE)
