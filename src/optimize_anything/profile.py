"""Turn Python and Node.js profiler data into ranked hotspots."""

from collections import defaultdict
import json
from pathlib import Path
import pstats
import sys
import tempfile

from .workspace import OptimizeError, execute, require


def python_hotspots(file, root):
    stats = pstats.Stats(str(file))
    hotspots = []
    for (path, line, name), (_, calls, own, total, _) in stats.stats.items():
        file = Path(path)
        label = str(file.relative_to(root)) if file.is_absolute() and file.is_relative_to(root) else path
        hotspots.append({
            "file": label, "line": line, "function": name, "calls": calls,
            "self_seconds": own, "inclusive_seconds": total,
        })
    return hotspots


def node_hotspots(file):
    profile = json.loads(file.read_bytes())
    elapsed = defaultdict(int)
    for node, micros in zip(profile.get("samples", []), profile.get("timeDeltas", []), strict=True):
        elapsed[node] += micros
    frames = defaultdict(float)
    for node in profile["nodes"]:
        frame = node["callFrame"]
        seconds = elapsed[node["id"]] / 1_000_000
        if seconds > 0 and frame["url"]:
            key = (frame["url"], frame["lineNumber"] + 1, frame["functionName"] or "(anonymous)")
            frames[key] += seconds
    return [
        {"file": file, "line": line, "function": name, "self_seconds": seconds}
        for (file, line, name), seconds in frames.items()
    ]


def profile(root, runtime, argv, timeout, top):
    with tempfile.TemporaryDirectory(prefix="optimize-profile-") as working:
        output = Path(working) / ("profile.pstats" if runtime == "python" else "profile.cpuprofile")
        if runtime == "python":
            command = [sys.executable, "-m", "cProfile", "-o", str(output), *argv]
        else:
            command = ["node", "--cpu-prof", f"--cpu-prof-dir={working}", "--cpu-prof-name=profile.cpuprofile", *argv]
        execution = require(execute(command, root, timeout), "Profiled workload")
        if not output.exists():
            raise OptimizeError("The runtime exited before writing a profile")
        hotspots = python_hotspots(output, root) if runtime == "python" else node_hotspots(output)
    hotspots.sort(key=lambda item: (-item["self_seconds"], item["file"], item["line"]))
    return {"runtime": runtime, "wall_seconds": execution.seconds, "hotspots": hotspots[:top]}
