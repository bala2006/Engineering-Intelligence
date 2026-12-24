"""Trusted Python probes run in a fresh interpreter in a disposable directory."""

import json
import runpy
import statistics
import sys
import time
import types
from pathlib import Path


def probe(checks, submission):
    if not __debug__:
        raise RuntimeError("checks need assertions enabled")
    suite = runpy.run_path(checks)
    source = Path(submission)
    app = (source.read_text(encoding="utf-8") if source.suffix == ".html"
           else types.SimpleNamespace(**runpy.run_path(str(source))))
    results = {}
    for name, fn in suite.items():
        if name.startswith(("feature_", "preserve_")):
            try:
                fn(app)
                results[name] = None
            except Exception as error:
                results[name] = f"{type(error).__name__}: {error}"[:512]
    samples = []
    if "workload" in suite and not any(results.values()):
        suite["workload"](app)
        for _ in range(7):
            start = time.perf_counter_ns()
            suite["workload"](app)
            samples.append((time.perf_counter_ns() - start) / 1e6)
    return {"tests": results, "workload_ms": statistics.median(samples) if samples else None}


if __name__ == "__main__":
    print(json.dumps(probe(*sys.argv[1:])))
