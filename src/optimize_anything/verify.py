"""Compare behavior, runtime, and footprint against an immutable baseline."""

from dataclasses import dataclass
from decimal import Decimal, InvalidOperation
import json
from pathlib import Path
import re
import statistics

from .discover import audit, remove_functions, size_summary
from .workspace import OptimizeError, execute, git, require, snapshot


class Rejected(OptimizeError):
    """A validation command rejected a proposed change."""


@dataclass(frozen=True)
class JsonNumber:
    value: Decimal

    @classmethod
    def parse(cls, text):
        return cls(Decimal(text))


def checks(path, options, expected=None):
    if options.prepare:
        require(execute(options.prepare, path, options.timeout), "Preparation")
    result = execute(options.check, path, options.timeout)
    if result.code:
        raise Rejected(f"Check exited with status {result.code}\n{result.diagnostic}".rstrip())
    if options.check_count is None:
        return None
    output = (result.stdout + b"\n" + result.stderr).decode(errors="replace")
    try:
        counts = [int(item.group(1)) for item in options.check_count.finditer(output)]
    except (IndexError, ValueError) as exc:
        raise OptimizeError("--check-count needs capture group 1 to match an integer") from exc
    if len(counts) != 1 or counts[0] <= 0:
        raise Rejected("Check output must contain exactly one positive test count")
    if expected is not None and counts[0] < expected:
        raise Rejected(f"Check count fell from {expected} to {counts[0]}")
    return counts[0]


def json_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key!r}")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError(f"invalid JSON constant: {value}")


def observed(result, mode):
    if mode == "bytes":
        return result.stdout
    try:
        return json.loads(
            result.stdout, object_pairs_hook=json_object, parse_constant=reject_constant,
            parse_int=JsonNumber.parse, parse_float=JsonNumber.parse,
        )
    except (ValueError, InvalidOperation, RecursionError) as exc:
        raise OptimizeError(f"Workload stdout must be one valid JSON value: {exc}") from exc


def workload(path, argv, options, *, proposed=False):
    result = execute(argv, path, options.timeout)
    if proposed and result.code:
        raise Rejected(f"Candidate workload exited with status {result.code}\n{result.diagnostic}".rstrip())
    return require(result, "Baseline workload")


def equivalent(result, expected, mode):
    try:
        actual = observed(result, mode)
    except OptimizeError as exc:
        raise Rejected(str(exc)) from exc
    if actual != expected:
        raise Rejected("Workload stdout differs from the baseline")


def measure_pair(baseline, candidate, options):
    argv = options.run
    expected = observed(workload(baseline, argv, options), options.output_mode)
    samples = [[], []]
    warmups = options.warmup
    for index in range(warmups + options.runs):
        order = ((0, baseline), (1, candidate))
        if index % 2:
            order = order[::-1]
        for side, path in order:
            result = workload(path, argv, options, proposed=bool(side))
            equivalent(result, expected, options.output_mode)
            if index >= warmups:
                samples[side].append(result.seconds)
    before, after = map(statistics.median, samples)
    paired = [100 * (1 - new / old) for old, new in zip(*samples, strict=True)]
    baseline_mad = statistics.median(abs(value - before) for value in samples[0])
    improvement = statistics.median(paired)
    return {
        "baseline_seconds": before, "candidate_seconds": after, "speedup": before / after,
        "improvement_percent": improvement, "baseline_mad_percent": 100 * baseline_mad / before,
        "pairs_improved": sum(value > 0 for value in paired), "runs_per_revision": options.runs,
        "warmups_per_revision": options.warmup, "samples_seconds": {
            "baseline": samples[0], "candidate": samples[1],
        },
    }


def gate(root, base, candidate, options):
    result = {
        "baseline": base, "candidate": candidate, "accepted": False,
        "test_count": {}, "benchmarks": None, "size": None, "reason": None,
    }
    try:
        with snapshot(root, base) as baseline, snapshot(root, candidate) as proposed:
            baseline_count = checks(baseline, options)
            result["test_count"]["baseline"] = baseline_count
            result["test_count"]["candidate"] = checks(proposed, options, baseline_count)
            for argv in options.compare:
                expected = observed(workload(baseline, argv, options), options.output_mode)
                equivalent(workload(proposed, argv, options, proposed=True), expected, options.output_mode)
            if options.run:
                result["benchmarks"] = measure_pair(baseline, proposed, options)
            if options.size is not None:
                before = size_summary(baseline, options.size)["bytes"]
                after = size_summary(proposed, options.size)["bytes"]
                result["size"] = {
                    "path": options.size, "baseline_bytes": before, "candidate_bytes": after,
                    "bytes_saved": before - after,
                }
            if options.min_speedup is not None and result["benchmarks"]["improvement_percent"] < options.min_speedup:
                raise Rejected(f"Paired runtime reduction is below {options.min_speedup:g}%")
            if options.min_bytes is not None and result["size"]["bytes_saved"] < options.min_bytes:
                raise Rejected(f"Footprint reduction is below {options.min_bytes:,} bytes")
    except Rejected as exc:
        result["reason"] = str(exc)
    else:
        result["accepted"] = True
    return result


def prune(root, base, options):
    with snapshot(root, base) as pristine:
        inventory = audit(pristine)
        available = {
            item["id"]: item for item in inventory["private_functions"] if item["auto_eligible"]
        }
        candidates = list(dict.fromkeys(options.ids)) if options.ids else list(available)[:options.limit]
        for item in candidates:
            if item not in available:
                raise OptimizeError(f"Function is ineligible for automatic removal: {item}")
        baseline_count = checks(pristine, options)

    accepted = []
    rejected = {}
    patch = b""

    def trial(batch):
        nonlocal patch
        with snapshot(root, base) as checkout:
            # The same revision and inventory are used for every trial.
            remove_functions(checkout, [*accepted, *batch], inventory=inventory)
            changed = [available[item]["path"] for item in [*accepted, *batch]]
            proposal = git(checkout, "diff", "--no-ext-diff", "--no-textconv", "--binary", "HEAD", "--", *sorted(set(changed)))
            try:
                checks(checkout, options, baseline_count)
            except Rejected as exc:
                return str(exc)
            patch = proposal
            accepted.extend(batch)
            return None

    def test(batch):
        reason = trial(batch)
        if reason and len(batch) == 1:
            rejected[batch[0]] = reason
        elif reason:
            middle = len(batch) // 2
            test(batch[:middle])
            test(batch[middle:])

    for start in range(0, len(candidates), options.batch_size):
        test(candidates[start:start + options.batch_size])

    if patch:
        try:
            with Path(options.patch).open("xb") as handle:
                handle.write(patch)
        except FileExistsError as exc:
            raise OptimizeError(f"Patch already exists: {options.patch}") from exc
    return {
        "baseline": base, "baseline_test_count": baseline_count, "accepted": accepted,
        "rejected": rejected, "lines_removed": sum(available[item]["lines"] for item in accepted),
        "patch": str(options.patch) if patch else None,
    }
