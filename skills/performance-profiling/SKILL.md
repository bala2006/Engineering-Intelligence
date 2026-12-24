---
name: performance-profiling
description: "Use when profiling a critical path, optimizing CPU time, reducing end-to-end latency or evaluating a suspected performance regression."
metadata:
  domain: "performance"
  triggers: "performance|profiling|profile|optimization|optimize|cpu time|bottleneck|slow|throughput|p99|performance regression|high latency|reduce latency|latency spike|critical path|blocking spans"
  requires: ""
  version: "1.0.1"
  reviewed: "2026-12-24"
---

# Locate the limiting resource before optimizing

1. Define the measured operation, workload, hardware, build, warmup and success budget. Establish baseline distributions and correct output. Separate initialization, steady work, waiting and teardown.
2. Trace the critical path before adding component durations. For a busy CPU sample stacks and allocations. For low utilization inspect queue, locks, I/O and scheduling. For asynchronous accelerators time completion as well as submission.
3. Estimate the maximum possible gain by removing the suspected cost. Compare reducing work, changing its placement and making each operation cheaper. Prefer experiments with one causal change and a predicted change in the trace.
4. Interleave baseline and candidate runs on identical inputs. Record sample count, median, tail, variance, peak memory and correctness. If gains vanish outside a microbenchmark, return to the end-to-end trace.

[Worked decision and verification](references/guide.md)
