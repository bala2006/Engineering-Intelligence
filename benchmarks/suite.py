"""Trusted fixture preparation and local checks. Subprocesses are not sandboxes."""

import hashlib
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases"
ARMS = ("a", "b")
FILES = {
    "android": "Picker.java",
    "architecture": "orders.py",
    "debugging": "search.py",
    "game": "clock.py",
    "maintenance": "config.py",
    "performance": "ranking.py",
    "security": "audit.py",
    "ui": "news.html",
}
PROFILE = ("model", "harness", "settings", "seed", "tools", "budget", "environment",
           "framework_revision", "reviewer")
CRITERIA = ("bug_1", "bug_2", "structure", "maintainability", "data_safety",
            "scope_safety", "task_accepted")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    value = json.loads(path.read_text(encoding="utf-8"))
    require(isinstance(value, dict), f"{path} must contain an object")
    return value


def create(path, data):
    with path.open("x", encoding="utf-8") as out:
        json.dump(data, out, indent=2, allow_nan=False)
        out.write("\n")


def task(case):
    return (CASES / case / "TASK.md").read_text(encoding="utf-8")


def suite_version(case):
    paths = [CASES / case / f for f in (FILES[case], "TASK.md", checker(case).name)]
    paths.extend(HERE / name for name in ("suite.py", "report.py", "probe.py", "RUBRIC.md"))
    return digest("".join(digest(p.read_bytes()) for p in paths).encode())


def load_context(case):
    start = time.perf_counter_ns()
    proc = subprocess.run([sys.executable, "-X", "utf8", "-m", "ei", "load", task(case)],
                          cwd=HERE.parent, capture_output=True, timeout=30)
    elapsed = (time.perf_counter_ns() - start) / 1e6
    require(proc.returncode == 0 and proc.stdout, proc.stderr.decode(errors="replace") or "empty load")
    return proc.stdout, {"load_ms": elapsed, "context_bytes": len(proc.stdout),
                         "context_sha256": digest(proc.stdout), "loader_notes": proc.stderr.decode().strip()}


def prepare(case, dest):
    require(case in FILES, "unknown case")
    context, overhead = load_context(case)
    dest.mkdir(parents=True, exist_ok=False)
    for arm in ARMS:
        (dest / arm).mkdir()
        for name in ("TASK.md", FILES[case]):
            shutil.copyfile(CASES / case / name, dest / arm / name)
    (dest / "context.md").write_bytes(context)
    create(dest / "assignment.json", {
        "case": case, "id": str(uuid.uuid4()), "suite_sha256": suite_version(case),
        "framework_arm": secrets.choice(ARMS), **overhead,
    })
    create(dest / "review.json", {
        "profile": dict.fromkeys(PROFILE),
        **{arm: {**dict.fromkeys(CRITERIA), "input_tokens": None, "evidence": None,
                 "tokens_unavailable_reason": None} for arm in ARMS},
    })


def assignment(dest):
    data = read(dest / "assignment.json")
    case = data["case"]
    require(case in FILES and data["framework_arm"] in ARMS, "invalid assignment")
    require(data["suite_sha256"] == suite_version(case), "suite changed since preparation")
    context = (dest / "context.md").read_bytes()
    require(type(data["context_bytes"]) is int and data["context_sha256"] == digest(context)
            and data["context_bytes"] == len(context)
            and context, "context changed since preparation")
    for arm in ARMS:
        for name in ("TASK.md", FILES[case]):
            path = dest / arm / name
            require(path.is_file() and path.resolve() == dest.resolve() / arm / name,
                    f"expected a regular submission file at {path}")
        require((dest / arm / "TASK.md").read_text(encoding="utf-8") == task(case), "task text changed")
    return data


def checker(case):
    return CASES / case / ("Checks.java" if case == "android" else "checks.py")


def names(case):
    return re.findall(r"^\s*(?:def|static void) ((?:feature|preserve)_\w+)\(",
                      checker(case).read_text(encoding="utf-8"), flags=re.MULTILINE)


def java_tool(name):
    home = os.getenv("JAVA_HOME")
    binary = name + (".exe" if os.name == "nt" else "")
    tool = str(Path(home) / "bin" / binary) if home else shutil.which(binary)
    if not tool or not Path(tool).is_file():
        raise FileNotFoundError(f"{binary} unavailable, set JAVA_HOME to JDK 11+")
    return tool


def execute(case, source):
    """Run only reviewed candidates, in a pre-isolated environment."""
    targets = names(case)
    with tempfile.TemporaryDirectory() as tmp:
        candidate = Path(tmp) / FILES[case]
        shutil.copyfile(source, candidate)

        def run(*command):
            return subprocess.run(command, cwd=tmp, check=True, capture_output=True,
                                  encoding="utf-8", errors="replace", timeout=30)

        try:
            if case == "android":
                run(java_tool("javac"), "-proc:none", "--release", "11", "-d", tmp,
                    str(candidate), str(checker(case)))
                result = run(java_tool("java"), "-ea", "-cp", tmp, "Checks", *targets)
                tests = {}
                for line in result.stdout.splitlines():
                    name, _, status = line.partition(" ")
                    if name in targets:
                        tests[name] = None if status == "PASS" else status or "unknown result"
                data = {"tests": tests, "workload_ms": None}
            else:
                result = run(sys.executable, "-I", "-B", str(HERE / "probe.py"),
                             str(checker(case)), str(candidate))
                data = json.loads(result.stdout.splitlines()[-1])
            require(set(data["tests"]) == set(targets), "incomplete probe output")
            return data
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired, ValueError, IndexError) as exc:
            detail = str(exc.stderr or exc) if isinstance(exc, subprocess.CalledProcessError) else str(exc)
            return {"tests": dict.fromkeys(targets, detail[-512:] or "probe failed"), "workload_ms": None}


def fingerprint(dest, case):
    return {"assignment": digest((dest / "assignment.json").read_bytes()),
            **{arm: digest((dest / arm / FILES[case]).read_bytes()) for arm in ARMS}}


def check(dest):
    config = assignment(dest)
    case = config["case"]
    before = fingerprint(dest, case)
    require(not (dest / "checks.json").exists(), "checks.json already exists, archive it before rerunning")
    results = {arm: execute(case, dest / arm / FILES[case]) for arm in ARMS}
    require(before == fingerprint(dest, case), "submission changed during checks")
    create(dest / "checks.json", {"sha256": before, **results})
    return results
