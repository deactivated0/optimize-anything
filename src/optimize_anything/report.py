"""Markdown output suitable for a pull request."""

def markdown(data):
    lines = [
        "# Optimization report", "",
        f"**Decision** {'Accepted' if data['accepted'] else 'Rejected'}", "",
        f"**Baseline** `{data['baseline']}`  ",
        f"**Candidate** `{data['candidate']}`", "",
    ]
    if data["reason"]:
        lines.extend([data["reason"], ""])
    if data["test_count"].get("baseline") is not None:
        counts = data["test_count"]
        lines.extend([f"**Recorded checks** {counts['baseline']} → {counts.get('candidate', 'failed')}", ""])
    rows = []
    if timing := data["benchmarks"]:
        rows.append(f"| Median wall time | {timing['baseline_seconds'] * 1000:.2f} ms | {timing['candidate_seconds'] * 1000:.2f} ms | {timing['speedup']:.2f}× |")
    if size := data["size"]:
        rows.append(f"| Size | {size['baseline_bytes']:,} B | {size['candidate_bytes']:,} B | {size['bytes_saved']:,} B saved |")
    if rows:
        lines.extend(["| Metric | Baseline | Candidate | Change |", "| --- | ---: | ---: | ---: |", *rows, ""])
    if timing:
        lines.extend([
            f"Median paired reduction **{timing['improvement_percent']:.2f}%** over "
            f"{timing['runs_per_revision']} timed pairs after {timing['warmups_per_revision']} warmups per revision.",
            f"Baseline median absolute deviation was {timing['baseline_mad_percent']:.2f}% of its median.",
            "",
        ])
    return "\n".join(lines)
