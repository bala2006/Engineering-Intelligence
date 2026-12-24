"""Exercise the installer against disposable projects only."""

from contextlib import redirect_stdout
from io import StringIO
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import install
from ei.catalog import write_index


SOURCE = Path(__file__).resolve().parents[1]


def make_source(root):
    """A tiny valid checkout with the real loader for repeated adapter checks."""
    root.mkdir()
    for file in ("ENGINEERING.md", "POLICY.md", "LICENSE", "install.py"):
        shutil.copyfile(SOURCE / file, root / file)
    for folder in ("adapters", "ei"):
        shutil.copytree(SOURCE / folder, root / folder, ignore=shutil.ignore_patterns("__pycache__"))
    skill = root / "skills" / "debugging-root-cause"
    (skill / "references").mkdir(parents=True)
    (skill / "references" / "guide.md").write_text("# Reproduction\n", encoding="utf-8")
    (skill / "SKILL.md").write_text(
        '---\nname: debugging-root-cause\ndescription: "Test routing"\nmetadata:\n'
        '  domain: "debugging"\n  triggers: "debug|regression"\n  requires: ""\n'
        '  version: "1.0.0"\n  reviewed: "2026-01-01"\n---\n# Test case\n'
        '[Reproduce](references/guide.md)\n',
        encoding="utf-8",
    )
    write_index(root)


class InstallerTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name).resolve()
        self.target = self.base / "work tree"
        self.target.mkdir()
        self.runtime = self.target / install.RUNTIME
        self.source = self.base / "framework"
        make_source(self.source)
        for context in (patch.object(install, "SOURCE", self.source), redirect_stdout(StringIO())):
            context.__enter__()
            self.addCleanup(context.__exit__, None, None, None)

    def test_native_pointers_and_round_trip(self):
        cases = {
            "codex": "AGENTS.md", "opencode": "AGENTS.md", "agents": "AGENTS.md",
            "gemini": "GEMINI.md", "claude": "CLAUDE.md",
            "cline": ".clinerules/engineering-intelligence.md",
            "cursor": ".cursor/rules/engineering-intelligence.mdc",
            "aider": None, "manual": None,
        }
        for harness, path in cases.items():
            with self.subTest(harness=harness):
                install.install(self.target, harness, False)
                self.assertEqual(install.inspect_install(self.target)[0], harness)
                if path:
                    body = (self.target / path).read_text(encoding="utf-8")
                    self.assertIn(".engineering-intelligence/ENGINEERING.md", body)
                    self.assertIn("POLICY.md", body)
                    if harness == "cursor":
                        self.assertIn("alwaysApply: true", body)
                install.uninstall(self.target, False)
                self.assertEqual(list(self.target.iterdir()), [])

    def test_detection_ambiguity_and_session(self):
        with patch.dict(os.environ, {"CODEX_THREAD_ID": "", "GEMINI_CLI": ""}):
            self.assertEqual(install.detect(self.target), "manual")
            (self.target / ".cursor").mkdir()
            self.assertEqual(install.detect(self.target), "cursor")
            (self.target / ".cline").mkdir()
            self.assertEqual(install.detect(self.target), "manual")
            os.environ["CODEX_THREAD_ID"] = "present"
            self.assertEqual(install.detect(self.target), "codex")
            os.environ["GEMINI_CLI"] = "1"
            self.assertEqual(install.detect(self.target), "manual")

    def test_existing_config_and_shadowing(self):
        existing = self.target / "CLAUDE.md"
        existing.write_bytes(b"custom\r\n")
        for harness in ("claude", "opencode", "codex"):
            install.install(self.target, harness, False)
            self.assertEqual(install.inspect_install(self.target)[0], "manual")
            self.assertFalse((self.target / "AGENTS.md").exists())
            install.uninstall(self.target, False)
            self.assertEqual(existing.read_bytes(), b"custom\r\n")

    def test_legacy_cline_file_keeps_manual_mode(self):
        existing = self.target / ".clinerules"
        existing.write_bytes(b"my rules")
        install.install(self.target, "cline", False)
        install.install(self.target, "cline", False)
        self.assertEqual(install.inspect_install(self.target)[0], "manual")
        install.uninstall(self.target, False)
        self.assertEqual(existing.read_bytes(), b"my rules")

    def test_dry_run_and_repeat_do_not_write(self):
        install.install(self.target, "cursor", True)
        self.assertEqual(list(self.target.iterdir()), [])
        (self.target / ".cursor").mkdir()
        install.install(self.target, "cursor", False)
        modified = self.runtime.stat().st_mtime_ns
        install.install(self.target, "auto", False)
        self.assertEqual(modified, self.runtime.stat().st_mtime_ns)
        with self.assertRaises(ValueError):
            install.install(self.target, "cline", False)
        install.uninstall(self.target, True)
        other = self.target / ".cursor" / "rules" / "other.mdc"
        other.write_bytes(b"keep")
        install.uninstall(self.target, False)
        self.assertEqual(other.read_bytes(), b"keep")

    def test_changed_files_and_untracked_paths_block_removal(self):
        install.install(self.target, "gemini", False)
        for path in (self.target / "GEMINI.md", self.runtime / "POLICY.md", self.target / install.RECEIPT):
            original = path.read_bytes()
            path.write_bytes(b'{"harness":"../../other"}')
            with self.assertRaises(ValueError):
                install.uninstall(self.target, False)
            self.assertEqual(path.read_bytes(), b'{"harness":"../../other"}')
            path.write_bytes(original)
        extra = self.runtime / "ei" / "other.py"
        extra.touch()
        with self.assertRaises(ValueError):
            install.uninstall(self.target, False)
        self.assertTrue(extra.exists())
        self.assertTrue((self.target / "GEMINI.md").exists())

    def test_foreign_runtime_and_failed_smoke(self):
        self.runtime.mkdir()
        with self.assertRaises(ValueError):
            install.install(self.target, "codex", False)
        self.runtime.rmdir()
        (self.source / "catalog.json").write_text("{}", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "validate failed"):
            install.install(self.target, "cursor", False)
        self.assertEqual(list(self.target.iterdir()), [])

    def test_generated_caches_are_verified_before_removal(self):
        install.install(self.target, "manual", False)
        subprocess.run([sys.executable, "-E", "-m", "ei", "--version"],
                       cwd=self.runtime, capture_output=True, check=True, timeout=20)
        install.inspect_install(self.target)
        bytecode = next((self.runtime / "ei" / "__pycache__").glob("*.pyc"))
        original = bytecode.read_bytes()
        bytecode.write_bytes(b"unexpected")
        with self.assertRaisesRegex(ValueError, "Unverified cache"):
            install.uninstall(self.target, False)
        self.assertEqual(bytecode.read_bytes(), b"unexpected")
        bytecode.write_bytes(original)
        install.uninstall(self.target, False)
        self.assertEqual(list(self.target.iterdir()), [])

    def test_removal_restores_files_on_error(self):
        install.install(self.target, "cursor", False)
        original_unlink = Path.unlink

        def deny_catalog(path):
            if path.name == "catalog.json":
                raise PermissionError("locked")
            return original_unlink(path)

        with patch.object(Path, "unlink", deny_catalog), self.assertRaises(PermissionError):
            install.uninstall(self.target, False)
        self.assertEqual(install.inspect_install(self.target)[0], "cursor")
        install.uninstall(self.target, False)
        self.assertEqual(list(self.target.iterdir()), [])

    def test_setup_rollback_preserves_concurrent_edits(self):
        pointer = self.target / "AGENTS.md"

        def fail_after_edit(_target):
            pointer.write_bytes(b"new contents")
            raise ValueError("verification failed")

        with patch.object(install, "smoke", fail_after_edit), self.assertRaises(ValueError):
            install.install(self.target, "agents", False)
        self.assertEqual(pointer.read_bytes(), b"new contents")
        self.assertFalse(self.runtime.exists())

    def test_reject_links(self):
        external = self.base / "unrelated"
        external.mkdir()
        marker = self.target / ".cursor"
        try:
            marker.symlink_to(external, target_is_directory=True)
        except OSError:
            if os.name != "nt":
                raise
            # Non-admin Windows runners often lack symlink privileges.
            info = type("Junction", (), {
                "st_mode": stat.S_IFDIR, "st_file_attributes": stat.FILE_ATTRIBUTE_REPARSE_POINT
            })
            with patch.object(Path, "lstat", return_value=info), self.assertRaises(ValueError):
                install.kind(marker)
        else:
            with self.assertRaises(ValueError):
                install.install(self.target, "cursor", False)
            self.assertEqual(list(external.iterdir()), [])
            self.assertFalse(self.runtime.exists())

    def test_real_checkout_cli(self):
        def run(action, *flags):
            result = subprocess.run(
                [sys.executable, "-I", "-B", str(SOURCE / "install.py"), action,
                 "--target", str(self.target), *flags],
                cwd=self.base, capture_output=True, timeout=90,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            return result.stdout

        run("install", "--harness", "codex")
        self.assertIn(b"Verified", run("verify"))
        run("uninstall")
        self.assertEqual(list(self.target.iterdir()), [])
