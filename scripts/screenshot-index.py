#!/usr/bin/env python3
"""Build the optional image index beside catalog.json in CI (Python 3.11+)."""
import hashlib
import json
import re
from pathlib import Path
import sys
import tomllib

bundle = json.loads(Path(sys.argv[1]).read_bytes())
root = Path("crates/ddl/ui/assets/screenshots").resolve()
images = {}
for name, text in bundle["files"].items():
    if name in {"hosts.toml", "tags.toml"}:
        continue
    recipe = tomllib.loads(text)
    if not recipe.get("screenshots"):
        continue
    asset = recipe["screenshots"][0]["asset"]
    if not re.fullmatch(r"[a-zA-Z0-9_-]+/[a-zA-Z0-9_-]+\.[jJ][pP][eE]?[gG]", asset):
        raise ValueError(f"unsupported screenshot path for {name}")
    path = root / asset
    if (path.resolve() != path or path.parent != root / recipe["id"]
            or not path.is_relative_to(root) or path.stat().st_size > 192 * 1024):
        raise ValueError(f"invalid screenshot for {name}")
    images[asset] = hashlib.sha256(path.read_bytes()).hexdigest()
index = json.dumps({"schema": 1, "serial": bundle["catalog_serial"],
                    "commit": bundle["source_commit"], "images": images},
                   sort_keys=True).encode()
if len(index) > 256 * 1024:
    raise ValueError("screenshot index exceeds the launcher limit")
Path(sys.argv[2]).write_bytes(index)
