---
name: optimize-anything
description: Improve runtime or reduce code and build size while preserving behavior. Use for slow workloads, CPU hotspots, targeted rewrites, dead code, unused dependencies, duplicate assets, or verifying an optimization against a Git baseline.
---

# Optimize Anything

## Establish the baseline

- Work from the target Git repository or pass `--repo /path/to/project`. Check `git status --short` and record the baseline commit. Preserve existing changes. Use a separate worktree if you need a clean comparison and the current checkout has unrelated edits.
- Choose the project's tests and a representative workload that runs to completion with stable output. Run the tests before changing code. If the baseline fails, report the failure and establish a passing check before accepting an optimization.
- Choose an outcome to measure, such as end-to-end runtime, tracked source bytes, or the size of a specific build output. Use identical inputs, build flags, environment, and output paths for both revisions.

## Find and implement the change

### Improve runtime

- Profile the real workload. For Python, use `optimize-anything profile --runtime python -- app.py`. For Node.js, use `optimize-anything profile --runtime node -- app.mjs`. Pass the workload's usual arguments and use `--executable` when it needs a specific interpreter. For other runtimes, use the project's existing profiler and compare revisions with `gate`.
- Use measured hotspots to pick one small change. Look for repeated work, excess allocation, avoidable I/O, and inefficient algorithms. If a native rewrite is appropriate, preserve the calling interface, return values, errors, and numeric behavior. Include integration and conversion costs in the timed workload.
- Test boundary cases and production-shaped inputs. Use synthetic or sanitized examples for sensitive data. Keep public behavior and test coverage intact.

### Reduce code or build size

- Run `optimize-anything audit` to identify eligible private Rust and Python functions. Run `optimize-anything size . --tracked` for tracked source or `optimize-anything size dist` for a built directory. Treat unused dependencies and duplicate files as review candidates. Check runtime loading, package exports, framework conventions, and build references before removing them.
- Generate a cleanup patch against the recorded baseline using the real test command. Add `--id 'src/lib.rs::unused_helper'` to focus on one candidate from the audit. Use `--check-count` when the test runner emits one stable count that can be captured by a regex.
- Review the accepted and rejected removals. Apply the patch only after inspecting its diff. For changes beyond eligible private functions, make a small manual edit and verify it against the same baseline.

```sh
baseline=$(git rev-parse HEAD)
patch_dir=$(mktemp -d)
optimize-anything prune --base "$baseline" \
  --check 'cargo test --locked' --patch "$patch_dir/cleanup.patch"
git apply --check "$patch_dir/cleanup.patch"
# Inspect the patch before applying it.
git apply "$patch_dir/cleanup.patch"
```

Use the target project's test command in place of the Rust example. A successful scan can yield no accepted removals. In that case, report the result and leave the checkout as it is.

## Verify the result

- Compare the baseline with a committed candidate that contains only the optimization. Use `--prepare` for worktree setup or reproducible builds. Use `--check` for the test command. Add repeatable `--compare` commands for edge cases.
- Use `--run` for paired timings and `--size` for bytes at the same file or directory in both revisions. Use `--min-speedup` to require a percentage reduction in wall time and `--min-bytes` to require a minimum size reduction. Pick thresholds that reflect the user's goal and measurement variability.
- The default compares exact stdout bytes. Use `--output-mode json` if every compared workload prints one JSON value. For case-based testing, use `optimize-anything replay --run './case-runner' --cases cases.jsonl` with one input JSON value per line. The harness should accept the case on stdin and return one JSON value on stdout. Run the same cases on both revisions.
- Inspect the gate result before accepting the change. Exit code `1` means rejection and `2` means a setup or execution error. Resolve mismatches or revert the candidate. Preserve assertions, thresholds, and input coverage.

```sh
optimize-anything gate "$baseline" "$candidate" \
  --prepare 'cargo build --release --locked' \
  --check 'cargo test --locked' \
  --run './target/release/my-app --input demo.json' \
  --size './target/release/my-app' \
  --runs 11 --format markdown
```

Set `candidate` to the commit containing the proposed change and replace the example commands and paths with the project's own. Report the baseline and candidate, tests and output parity, before and after time or size with units, and any uncertainty in the measurement. Attribute speed gains and size changes to the edits that were measured. Give the patch path or commit so the change can be reviewed or reversed.
