import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from benchmarks import suite
from benchmarks.report import report


class BenchmarkProbes(unittest.TestCase):
    def verify_exercise(self, case):
        filename = suite.FILES[case]
        seed = suite.execute(case, suite.CASES / case / filename)
        expected = {name: name.startswith("preserve_") for name in suite.names(case)}
        self.assertEqual(len(expected), 3)
        self.assertEqual({k: v is None for k, v in seed["tests"].items()}, expected, seed)
        reference = suite.execute(case, suite.HERE / "references" / filename)
        self.assertEqual(reference["tests"], dict.fromkeys(expected))
        if case == "performance":
            self.assertGreater(reference["workload_ms"], 0)

    def test_python_and_html_controls(self):
        for case in suite.FILES:
            if case != "android":
                with self.subTest(case=case):
                    self.verify_exercise(case)

    def test_java_controls(self):
        try:
            for tool in ("javac", "java"):
                suite.java_tool(tool)
        except FileNotFoundError as error:
            self.skipTest(str(error))
        self.verify_exercise("android")

    def test_invalid_submission_is_recorded(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "clock.py"
            source.write_text("class Clock(", encoding="utf-8")
            result = suite.execute("game", source)
            self.assertTrue(all(result["tests"].values()))


class PairedProtocol(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dest = Path(temp.name) / "pair"
        context = b"synthetic context"
        metadata = {"load_ms": 4.0, "context_sha256": suite.digest(context), "context_bytes": len(context)}
        with patch.object(suite, "load_context", return_value=(context, metadata)):
            suite.prepare("game", self.dest)
            with self.assertRaises(FileExistsError):
                suite.prepare("game", self.dest)
        self.arm = suite.assignment(self.dest)["framework_arm"]
        shutil.copyfile(suite.HERE / "references" / "clock.py", self.dest / self.arm / "clock.py")
        self.review = suite.read(self.dest / "review.json")
        self.review["profile"] = dict.fromkeys(suite.PROFILE, "synthetic")
        for arm in suite.ARMS:
            self.review[arm] = {
                **dict.fromkeys(suite.CRITERIA, arm == self.arm),
                "evidence": "unit test", "input_tokens": 250 if arm == self.arm else 150,
            }

    def save_review(self):
        (self.dest / "review.json").write_text(json.dumps(self.review), encoding="utf-8")

    def test_scoring_and_staleness(self):
        suite.check(self.dest)
        with self.assertRaisesRegex(ValueError, "profile"):
            report([self.dest])
        self.save_review()
        metrics = report([self.dest])["paired_means"]
        self.assertEqual(metrics["task_completion"]["delta"], 1)
        self.assertEqual(metrics["input_tokens"]["delta"], 100)
        self.assertEqual(metrics["regression_rate"]["delta"], 0)
        self.assertAlmostEqual(metrics["test_pass_rate"]["delta"], 2 / 3)
        self.assertEqual(metrics["workload_ms"], {"n": 0})
        with self.assertRaisesRegex(ValueError, "unique"):
            report([self.dest, self.dest])
        with self.assertRaisesRegex(ValueError, "already exists"):
            suite.check(self.dest)
        (self.dest / "a" / "clock.py").write_text("", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "changed after"):
            report([self.dest])

    def test_metric_validation(self):
        suite.check(self.dest)
        review = self.review[self.arm]
        for key, bad in (("structure", 1), ("input_tokens", -1), ("input_tokens", True),
                         ("input_tokens", float("nan")), ("evidence", "")):
            with self.subTest(key=key, value=bad):
                with patch.dict(review, {key: bad}):
                    self.save_review()
                    with self.assertRaises(ValueError):
                        report([self.dest])
        review.update(input_tokens=None, tokens_unavailable_reason="harness has no telemetry")
        self.save_review()
        self.assertEqual(report([self.dest])["paired_means"]["input_tokens"], {"n": 0})

    def test_context_and_task_integrity(self):
        for path in ("context.md", "a/TASK.md"):
            file = self.dest / path
            content = file.read_bytes()
            file.write_bytes(b"drift")
            with self.assertRaisesRegex(ValueError, "changed"):
                suite.check(self.dest)
            file.write_bytes(content)
