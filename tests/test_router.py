"""Test the published library, path-based CLI, routing and context bounds."""

import json
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from ei.catalog import ROOT, build, catalog, closure, read, unpack, validate
from ei.router import rank, render, select


class Routing(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = catalog()

    def test_index_matches_library(self):
        self.assertEqual(validate(), self.data)
        self.assertEqual(build(), build())

    def test_every_skill_is_addressable_and_complete(self):
        for name, meta in self.data["skills"].items():
            with self.subTest(skill=name):
                self.assertIn(name, self.data["domains"][meta["domain"]])
                self.assertEqual(rank(self.data, name)[0]["id"], name)
                plan = select(self.data, deep=[name])
                result = render(self.data, plan)
                self.assertEqual(result.count("<!-- skills/"), len(plan["skills"]) + 1)
                self.assertEqual(len(result.encode()), plan["bytes"])
                self.assertLessEqual(plan["bytes"], plan["budget"])
                body = unpack(read(ROOT, f"skills/{name}/SKILL.md"))[2]
                guide = read(ROOT, f"skills/{name}/references/guide.md")
                self.assertGreaterEqual(len(body.split()), 90)
                self.assertGreaterEqual(len(guide.split()), 110)
                self.assertNotIn("TODO", body + guide)
                self.assertGreaterEqual(len(meta["triggers"]), 4)

    def test_no_duplicate_worked_examples(self):
        guides = [m["guide"]["sha256"] for m in self.data["skills"].values()]
        self.assertEqual(len(guides), len(set(guides)))

    def test_negative_and_positive_contexts(self):
        cases = [
            ("docker compose volume", "ops-containers", "mobile-compose"),
            ("database permissions", "security-controls", "mobile-permissions"),
            ("React rendering twice", "frontend-async-state", "game-rendering"),
            ("CLI error message", "debugging-root-cause", "design-forms"),
            ("A gift in a fit", "reasoning-framing", "repository-git"),
            ("VULKAN swap-chain", "game-vulkan", "game-opengl"),
        ]
        for task, want, avoid in cases:
            with self.subTest(task=task):
                plan = select(self.data, task)
                self.assertIn(want, plan["skills"])
                self.assertNotIn(avoid, plan["skills"])

    def test_realistic_routing(self):
        expected = {"debugging": "debugging-races", "security": "security-logging",
                    "architecture": "distributed-delivery", "maintenance": "repository-maintenance",
                    "android": "mobile-android-state", "ui": "design-accessibility",
                    "game": "game-engine-loop", "performance": "software-algorithms"}
        for case, want in expected.items():
            with self.subTest(case=case):
                plan = select(self.data, read(ROOT, f"benchmarks/cases/{case}/TASK.md"))
                self.assertIn(want, plan["skills"])
                if case == "ui":
                    self.assertNotIn("backend-http", plan["skills"])
                self.assertFalse(plan["fallback"])

    def test_only_needed_files_read(self):
        with patch("ei.router.read", wraps=read) as reads:
            plan = select(self.data, "debug a regression")
            render(self.data, plan)
            touched = {call.args[1] for call in reads.call_args_list}
            self.assertEqual(touched, {"POLICY.md", "skills/debugging-root-cause/SKILL.md"})

    def test_cross_domain_and_context_changes(self):
        plan = select(self.data, "Flutter and SQL", active=["mobile-flutter", "repository-review"])
        self.assertEqual(set(plan["skills"]), {"mobile-flutter", "data-queries"})
        self.assertEqual(plan["add"], ["data-queries"])
        self.assertEqual(plan["release"], ["repository-review"])
        self.assertEqual(select(self.data, "Flutter and SQL", domain="data")["skills"], ["data-queries"])
        with self.assertRaises(ValueError):
            select(self.data, "Flutter", domain="data")

    def test_budget_is_exact_and_atomic(self):
        task = "race condition"
        full = select(self.data, task)
        self.assertEqual(full["skills"], ["debugging-root-cause", "debugging-races"])
        self.assertEqual(select(self.data, task, budget=full["bytes"])["skills"], full["skills"])
        with self.assertRaises(ValueError):
            select(self.data, task, budget=full["bytes"] - 1)
        with self.assertRaises(ValueError):
            select(self.data, deep=["debugging-races"], budget=full["bytes"])
        with self.assertRaises(ValueError):
            select(self.data, task, budget=10)
        small = select(self.data, task + " and git", budget=full["bytes"])
        self.assertIn({"id": "repository-git", "reason": "budget"}, small["deferred"])

    def test_repeat_selection_and_limit(self):
        skill = "debugging-races"
        plan = select(self.data, "git", include=[skill], deep=[skill] * 2, limit=1)
        self.assertEqual(plan["skills"], ["debugging-root-cause", skill])
        self.assertEqual(plan["deep"], [skill])
        self.assertEqual(plan["deferred"], [{"id": "repository-git", "reason": "limit"}])
        self.assertEqual(render(self.data, plan).count("mandatory gates"), 1)

    def test_graph_errors_and_diamond(self):
        graph = {k: {"requires": list(v)} for k, v in {"a": "bc", "b": "d", "c": "d", "d": ""}.items()}
        self.assertEqual(closure(graph, ["a", "b"]), list("dbca"))
        graph["d"]["requires"] = ["a"]
        with self.assertRaisesRegex(ValueError, "cycle"):
            closure(graph, ["a"])
        with self.assertRaisesRegex(ValueError, "unknown"):
            closure(graph, ["x"])

    def test_malformed_frontmatter(self):
        source = read(ROOT, "skills/debugging-root-cause/SKILL.md")
        for before, after in [("root-cause", "root--cause"), ("triggers:", "bad:"),
                              ("1.0.0", "unreleased"), ('requires: ""', 'requires: "x|x"'),
                              ("references/guide.md", "../missing")]:
            with self.subTest(before=before), self.assertRaises(ValueError):
                unpack(source.replace(before, after))

    def test_selected_content_drift_fails_closed(self):
        plan = select(self.data, "git")
        with patch("ei.router.read", side_effect=lambda root, rel: read(root, rel) + "changed"):
            with self.assertRaisesRegex(ValueError, "policy drift"):
                render(self.data, plan)
        with patch("ei.router.read", side_effect=lambda root, rel: read(root, rel) +
                   ("changed" if rel.endswith("SKILL.md") else "")):
            with self.assertRaisesRegex(ValueError, "body drift"):
                render(self.data, plan)

    def invoke(self, *args):
        with tempfile.TemporaryDirectory() as outside:
            return subprocess.run([sys.executable, "-I", "-B", str(ROOT / "ei"), *args],
                                  capture_output=True, cwd=outside, timeout=20)

    def test_external_cli(self):
        route = self.invoke("route", "debug a regression", "--json")
        self.assertEqual(route.returncode, 0, route.stderr)
        result = self.invoke("load", "debug a regression")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(result.stdout), json.loads(route.stdout)["bytes"])
        self.assertTrue(result.stdout.startswith(read(ROOT, "POLICY.md").strip().encode()))
        for args in [("load", "--skill", "../x"), ("load", "git", "--limit", "0"),
                     ("route", "--domain", "unknown", "task"), ("load",)]:
            self.assertNotEqual(self.invoke(*args).returncode, 0)

    def test_staleness_audit(self):
        audit = self.invoke("audit", "--as-of", "2200-01-01")
        self.assertEqual(audit.returncode, 1)
        self.assertEqual(set(json.loads(audit.stdout)), set(self.data["skills"]))
