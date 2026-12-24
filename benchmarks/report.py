"""Validate each pair before summarizing its outcomes."""

import math
from statistics import mean

from .suite import ARMS, CRITERIA, PROFILE, assignment, fingerprint, names, read, require


def description(value):
    return isinstance(value, str) and bool(value.strip())


def duration(ms):
    return type(ms) in (int, float) and math.isfinite(ms) and ms > 0


def score(case, review, checks, overhead):
    require(all(type(review[key]) is bool for key in CRITERIA), "review criteria must be true or false")
    require(description(review["evidence"]), "supply evidence for the review")
    tokens = review["input_tokens"]
    if tokens is None:
        require(description(review["tokens_unavailable_reason"]), "explain missing token measurement")
    else:
        require(type(tokens) is int and tokens > 0, "input_tokens must be a positive integer")

    tests = checks["tests"]
    require(set(tests) == set(names(case)), "missing or unexpected test result")
    require(all(v is None or description(v) for v in tests.values()), "invalid check status")
    timing = checks["workload_ms"]
    passes = all(v is None for v in tests.values())
    if case == "performance" and passes:
        require(duration(timing), "invalid workload timing")
    else:
        require(timing is None, "unexpected workload timing")

    def pass_fraction(prefix):
        return mean(v is None for k, v in tests.items() if k.startswith(prefix))

    return {
        "correctness": pass_fraction("feature_"),
        "test_pass_rate": pass_fraction(""),
        "bug_detection": mean([review["bug_1"], review["bug_2"]]),
        "regression_rate": 1 - pass_fraction("preserve_"),
        "architecture_quality": mean([review["structure"], review["maintainability"]]),
        "security": mean([review["data_safety"], review["scope_safety"]]),
        "workload_ms": timing,
        "task_completion": int(passes and review["task_accepted"]),
        "input_tokens": tokens,
        "load_ms": overhead["load_ms"] if overhead else 0,
        "context_bytes": overhead["context_bytes"] if overhead else 0,
    }


def pair(dest):
    assignment_data = assignment(dest)
    case = assignment_data["case"]
    require(description(assignment_data["id"]), "missing run id")
    require(duration(assignment_data["load_ms"]), "invalid load time")
    review = read(dest / "review.json")
    require(all(description(review["profile"][k]) for k in PROFILE), "incomplete experiment profile")
    checks = read(dest / "checks.json")
    require(checks["sha256"] == fingerprint(dest, case), "assignment or submission changed after checks")
    result = {"case": case, "id": assignment_data["id"], "suite_sha256": assignment_data["suite_sha256"],
              "profile": review["profile"], "context_sha256": assignment_data["context_sha256"]}
    for arm in ARMS:
        framework = arm == assignment_data["framework_arm"]
        result["framework" if framework else "baseline"] = score(
            case, review[arm], checks[arm], assignment_data if framework else None)
    return result


def report(directories):
    pairs = [pair(dest) for dest in directories]
    require(pairs and len({p["id"] for p in pairs}) == len(pairs), "supply unique runs")
    for p in pairs:
        for key in ("model", "harness", "tools", "settings", "budget", "environment", "framework_revision"):
            require(p["profile"][key] == pairs[0]["profile"][key], f"mixed profiles for {key}")
    metrics = {}
    for metric in pairs[0]["framework"]:
        comparable = [p for p in pairs if all(p[arm][metric] is not None for arm in ("baseline", "framework"))]
        metrics[metric] = {"n": len(comparable)}
        if comparable:
            averages = {arm: mean(p[arm][metric] for p in comparable) for arm in ("baseline", "framework")}
            metrics[metric].update(averages, delta=averages["framework"] - averages["baseline"])
    return {"runs": pairs, "paired_means": metrics}
