"""Render the README benchmark chart from the committed measurements."""

import json
from pathlib import Path

from matplotlib import pyplot as plt


ROOT = Path(__file__).resolve().parents[1]
DARK = "#0e181b"
TEXT = "#f0f4f0"
MUTED = "#a8b8b7"
COLORS = ["#e7a27c", "#74cdbf"]


def panel(ax, title, values, labels, detail):
    ax.set_title(title, loc="left", color=TEXT, fontsize=17, fontweight="bold", pad=16)
    ax.barh([1, 0], values, height=0.38, color=COLORS, edgecolor="none")
    ax.set_xlim(0, max(values) * 1.31)
    ax.set_ylim(-0.54, 1.61)
    ax.set_axis_off()
    for row, value, label, name in zip([1, 0], values, labels, ["Baseline", "Optimized"], strict=True):
        ax.text(0, row + 0.30, name, color=MUTED, fontsize=10, va="center")
        ax.text(value + max(values) * 0.026, row, label, color=TEXT, fontsize=12, fontweight="bold", va="center")
    ax.text(0, -0.52, detail, color=COLORS[1], fontsize=11, fontweight="bold")


def main():
    data = json.loads((ROOT / "benchmarks/results.json").read_text(encoding="utf-8"))
    timings = data["catalog"]["benchmarks"]
    bundle = data["bundle"]["size"]
    elapsed = [timings[f"{side}_seconds"] * 1000 for side in ("baseline", "candidate")]
    kib = [bundle[f"{side}_bytes"] / 1024 for side in ("baseline", "candidate")]
    reduction = 100 * bundle["bytes_saved"] / bundle["baseline_bytes"]

    fig, axes = plt.subplots(1, 2, figsize=(10.6, 3.8), facecolor=DARK)
    fig.subplots_adjust(left=0.061, right=0.97, top=0.65, bottom=0.19, wspace=0.17)
    fig.text(0.061, 0.886, "Measured optimization results", color=TEXT, fontsize=23, fontweight="bold")
    fig.text(0.061, 0.810, "Two reproducible workloads with matching outputs", color=MUTED, fontsize=11)
    panel(axes[0], "Catalog lookup", elapsed, [f"{value:,.1f} ms" for value in elapsed],
          f"{timings['speedup']:.1f}× faster median wall time")
    panel(axes[1], "Asset bundle", kib, [f"{value:,.1f} KiB" for value in kib],
          f"{reduction:.1f}% fewer bytes on disk")
    fig.text(0.061, 0.071, f"{timings['runs_per_revision']} timed pairs  ·  Python {data['environment']['python']}  ·  Linux x86-64",
             color=MUTED, fontsize=9)
    fig.savefig(ROOT / "docs/assets/benchmarks.png", dpi=160, facecolor=DARK)
    plt.close(fig)


if __name__ == "__main__":
    main()
