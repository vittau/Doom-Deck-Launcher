#!/usr/bin/env python3
"""Tests for prune-target.py. Run: python3 scripts/test_prune_target.py"""
import importlib.util
import os
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "prune_target", Path(__file__).with_name("prune-target.py"))
prune_target = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(prune_target)

DAY = 86400
NOW = 1_700_000_000
OLD, NEW, DEP = "a" * 16, "b" * 16, "c" * 16


class StalePaths(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.profile = Path(temp.name)

    def add(self, name, age_days):
        path = self.profile / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
        for p in (path, path.parent):
            os.utime(p, (NOW - age_days * DAY,) * 2)

    def stale(self, days=7):
        paths = prune_target.stale_paths(self.profile, {"ddl", "ddl-core"}, days)
        return {str(p.relative_to(self.profile)) for p in paths}

    def test_removes_only_abandoned_workspace_artifacts(self):
        self.add(f".fingerprint/ddl-core-{OLD}/invoked.timestamp", 30)
        self.add(f".fingerprint/ddl-core-{NEW}/invoked.timestamp", 0)
        self.add(f".fingerprint/serde-{DEP}/invoked.timestamp", 90)
        self.add("incremental/ddl_core-old/s-1", 30)
        self.add("incremental/ddl_core-new/s-1", 0)
        for name in (f"removed_test-{OLD}", f"removed_test-{OLD}.d", f"libddl_core-{NEW}.rlib",
                     f"libserde-{DEP}.rlib", "unhashed"):
            self.add(f"deps/{name}", 30)
        self.add(f"build/ddl-core-{OLD}/output", 30)
        self.assertEqual(self.stale(), {
            f".fingerprint/ddl-core-{OLD}", "incremental/ddl_core-old",
            f"deps/removed_test-{OLD}", f"deps/removed_test-{OLD}.d", f"build/ddl-core-{OLD}",
        })

    def test_a_pause_in_development_expires_nothing(self):
        self.add(f".fingerprint/ddl-{OLD}/invoked.timestamp", 101)
        self.add("incremental/ddl-x/s-1", 100)
        self.assertEqual(self.stale(), set())

    def test_empty_profile(self):
        self.assertEqual(self.stale(), set())


if __name__ == "__main__":
    unittest.main()
