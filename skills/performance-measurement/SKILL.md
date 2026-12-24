---
name: performance-measurement
description: "Use when measuring performance claims, estimating variability or comparing runtime implementations."
metadata:
  domain: "performance"
  triggers: "benchmark|measurement|benchmarking|microbenchmark|percentile|variance|load test|performance test|speedup"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Design a benchmark that can change a decision

1. Write the comparison question, minimum useful effect, stopping rule and guard metrics before running candidates. Define a unit of independent replication. Repeated samples from one warmed process may share state.
2. Choose representative datasets and boundary cases. Pin versions, seeds, hardware and concurrency. Put setup outside the timed region only when the user does not pay that cost. Verify results are consumed and equivalent.
3. Pair runs on matched inputs and alternate order to reduce drift. For service tests distinguish scheduled arrivals from closed-loop clients that slow down as latency rises. Record failures, missed deadlines and unfinished work.
4. Report raw pairs and uncertainty. Analyze ratios or differences per pair before aggregation. When noise spans the decision threshold, report inconclusive results and investigate variance before extending trials.

[Worked decision and verification](references/guide.md)
