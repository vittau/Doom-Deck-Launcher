#!/usr/bin/env python3
"""Delete abandoned Cargo artifacts of the workspace crates from `target/`.

Usage: prune-target.py [--days N] [--dry-run]

Cargo never removes the output of an old version, feature set or deleted test, so `target/`
grows without limit. This removes workspace-crate artifacts last built more than N days
(default 7) before the newest one, so a pause in development expires nothing. It keeps
third-party dependencies, which are old but still in use, and anything Cargo did not write
(`target/headless`, `target/vector-frames`). It refuses to run while a build holds the lock.
"""
import argparse
import fcntl
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

UNIT = re.compile(r"(.+)-([0-9a-f]{16})")
HASH = re.compile(r"-([0-9a-f]{16})(?=\.|$)")


def newest_mtime(path):
    return max(p.lstat().st_mtime for p in [path, *path.rglob("*")])


def children(path):
    return list(path.iterdir()) if path.is_dir() else []


def stale_paths(profile, packages, days):
    """Paths under one profile directory (e.g. target/debug) that are safe to delete."""
    units = {}
    for path in children(profile / ".fingerprint"):
        match = UNIT.fullmatch(path.name)
        if match and match[1] in packages:
            units[path] = (match[2], newest_mtime(path))
    # Only workspace crates are compiled incrementally, so every entry here is ours.
    incremental = {path: newest_mtime(path) for path in children(profile / "incremental")}
    times = [mtime for _, mtime in units.values()] + list(incremental.values())
    if not times:
        return []
    cutoff = max(times) - days * 86400
    stale = [path for path, mtime in incremental.items() if mtime < cutoff]
    hashes = set()
    for path, (unit_hash, mtime) in units.items():
        if mtime < cutoff:
            stale.append(path)
            hashes.add(unit_hash)
    for folder in ("deps", "build", "examples"):
        for path in children(profile / folder):
            match = HASH.search(path.name)
            if match and match[1] in hashes:
                stale.append(path)
    return stale


def disk_size(path):
    files = [path, *path.rglob("*")] if path.is_dir() and not path.is_symlink() else [path]
    return sum(p.lstat().st_blocks * 512 for p in files)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--days", type=float, default=7)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    if args.days < 0:
        parser.error("--days must not be negative")

    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"],
        cwd=Path(__file__).resolve().parent.parent,
    ))
    packages = {package["name"] for package in metadata["packages"]}
    target = Path(metadata["target_directory"])

    locks = []  # Held until exit, so Cargo waits instead of racing the deletion.
    for path in target.glob("*/.cargo*-lock"):
        lock = path.open("r+")
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            sys.exit(f"A Cargo build is using {path.parent}; try again when it finishes.")
        locks.append(lock)

    count = size = 0
    for fingerprints in target.glob("*/.fingerprint"):
        for path in stale_paths(fingerprints.parent, packages, args.days):
            count += 1
            size += disk_size(path)
            if args.dry_run:
                continue
            if path.is_dir() and not path.is_symlink():
                shutil.rmtree(path)
            else:
                path.unlink()
    verb = "Would remove" if args.dry_run else "Removed"
    print(f"{verb} {count} stale items, {size / 2**30:.1f} GiB, from {target}")


if __name__ == "__main__":
    main()
