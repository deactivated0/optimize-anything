"""Build and verify a file bundle whose public names are mapped by a manifest."""

import hashlib
import json
from pathlib import Path
import random
import sys


def build(deduplicate):
    output = Path("dist")
    output.mkdir(exist_ok=True)
    randomizer = random.Random(2026)
    assets = [randomizer.randbytes(128 * 1024) for _ in range(5)]
    manifest = {}
    for logical_id, asset in enumerate([*assets, *assets[:4]]):
        digest = hashlib.sha256(asset).hexdigest()
        name = digest if deduplicate else f"blob-{logical_id}"
        if not (output / name).exists():
            (output / name).write_bytes(asset)
        manifest[f"asset-{logical_id}"] = name
    (output / "manifest.json").write_text(json.dumps(manifest, sort_keys=True), encoding="utf-8")


def inspect():
    output = Path("dist")
    manifest = json.loads((output / "manifest.json").read_text(encoding="utf-8"))
    print(json.dumps({
        key: hashlib.sha256((output / name).read_bytes()).hexdigest()
        for key, name in manifest.items()
    }, sort_keys=True))


if __name__ == "__main__":
    if sys.argv[1:] == ["build"]:
        build(False)
    else:
        inspect()
