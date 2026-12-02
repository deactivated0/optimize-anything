# optimize-anything

**A Rust CLI that cuts dead code, measures what shrank, and verifies performance changes.**

[![MIT license](https://img.shields.io/badge/license-MIT-92704d)](LICENSE)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-81462c)](#install)
[![Tests](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml/badge.svg)](https://github.com/deactivated0/optimize-anything/actions/workflows/test.yml)

<img src="docs/assets/cover.webp" width="100%" alt="Sepia woodblock of a bookbinder’s paper shear trimming a stack of printed pages.">

**[Install](#install) · [Usage](#usage) · [Benchmarks](#benchmarks) · [Verification](#what-verification-covers)**

Use `audit` to find unused Rust and Python functions, then use `prune` to remove eligible code in temporary Git worktrees. Only removals that pass your tests make it into the patch. Use `size` to inspect large files and duplicates, and `gate` to verify output parity, runtime, and size budgets across revisions.

## Install

Build with Rust 1.85 or later, a C toolchain for linking and compiling the parser dependencies, and Git 2.28 or later.

```sh
cargo install --locked --git https://github.com/deactivated0/optimize-anything.git --bin optimize-anything
optimize-anything --version
```

From a local checkout, run `cargo install --locked --path . --bin optimize-anything`.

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

### Shrinking a bloated Rust source file

<img src="docs/assets/shrink-benchmark.svg" width="100%" alt="Automatic cleanup reduced the catalog source from 2,577 to 97 lines. A separate lookup rewrite cut median wall time from 389.32 to 3.01 milliseconds.">

| Stage | Source lines | Source size | Median lookup time |
| --- | ---: | ---: | ---: |
| Before | 2,577 | 83,042 B | 389.32 ms |
| After automatic `prune` | **97** | **2,026 B** | Untimed |
| After indexing the lookup | 44 | 1,713 B | **3.01 ms** |

The [deliberately bloated catalog](benchmarks/fixtures/bloated-catalog/catalog.rs) has 40 unused legacy routines. The live lookup also clones and scans the entire catalog for each query. `prune` removed all 40 routines and **97.6% of the file’s source bytes**. This measures the source file, including blank lines.

A separate change precomputes a hash index that keeps the first price for each ID. The **129.25×** speedup is the ratio of median process wall times for 30,000 queries over 24,000 catalog rows. It compares the original with the indexed candidate. The cleanup-only gate and the indexed gate both passed all five tests and the output checks, including missing keys, duplicate IDs, and empty input.

The measurement used 11 timed pairs after two warmup pairs on Linux x86-64, with Rust 1.100.1 on an AMD EPYC 9V74. Run the benchmark to reproduce the measurements and regenerate the chart.

```sh
cargo build --locked --release --bins
./target/release/bench-shrink \
  --output benchmarks/shrink-results.json \
  --chart docs/assets/shrink-benchmark.svg
```

[Fixture tests](benchmarks/fixtures/bloated-catalog/checks.rs) · [Raw cleanup and timing results](benchmarks/shrink-results.json)

### Cross-language catalog and asset footprint

<img src="docs/assets/benchmarks.svg" width="100%" alt="Before and after median wall times and file sizes for nine toolchains. Before uses a linear scan and after uses an indexed lookup.">

| Toolchain | Time before | Time after | Speedup | File measured | Size before | Size after |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| PHP | 436.51 ms | 13.73 ms | **31.79×** | Script | 754 B | 754 B |
| C | 12.96 ms | 1.38 ms | **9.41×** | Executable | 15,960 B | 16,008 B |
| Rust | 10.35 ms | 1.44 ms | **7.19×** | Executable | 4,493,688 B | 4,493,784 B |
| Python | 1123.90 ms | 18.19 ms | **61.79×** | Script | 819 B | 819 B |
| Fortran | 13.88 ms | 1.66 ms | **8.34×** | Executable | 16,304 B | 16,384 B |
| Go | 31.79 ms | 1.85 ms | **17.20×** | Executable | 2,346,873 B | 2,347,129 B |
| TypeScript (Bun) | 35.51 ms | 6.82 ms | **5.21×** | Script | 764 B | 764 B |
| Zig | 21.38 ms | 0.49 ms | **43.58×** | Executable | 914,656 B | 915,472 B |
| Goose | 13.74 ms | 1.43 ms | **9.61×** | Executable | 75,480 B | 75,512 B |

| Footprint | Before | After | Reduction |
| --- | ---: | ---: | ---: |
| Asset bundle | 1,179,739 B | 655,964 B | **44.4%** |

The catalog benchmark compares repeated linear lookups with a direct index over the same deterministic dataset of 5,000 rows and 7,000 queries. Every warmup and timed sample must match the checksum computed by the Rust runner. The asset fixture separately verifies the bytes of all nine logical assets after deduplication.

The table reports median **process wall time** over 11 timed pairs after two warmup pairs on Linux x86-64 with an AMD EPYC 9V74. Wall time includes startup and any runtime compilation. Native builds happen before timing. Each toolchain uses the same flags for both implementations. The results show a specific algorithm change within each toolchain and are sensitive to startup cost and workload size. [Raw samples, tool versions, and environment](benchmarks/results.json)

File sizes are the bytes of the compiled executable as emitted by the compiler, or the script passed to PHP, Python, or Bun. They exclude the toolchain, separately installed runtimes, and shared libraries. Script sizes are the same in both modes because the workload switches between the two implementations by changing one character.

#### Reproduce the cross-language results

```sh
cargo run --locked --release --bin bench-suite -- \
  --runs 11 --warmups 2 --output benchmarks/results.json \
  --chart docs/assets/benchmarks.svg
```

For every row, put `php`, `gcc`, `rustc`, `python3`, `gfortran`, `go`, `bun`, `zig`, and the Goose language compiler `goose` on your path. The Zig fixture targets Zig 0.15.2. The Goose fixture was built with v2026.4. Select a subset with `--only rust,c`. [Fixture sources](benchmarks/fixtures)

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
