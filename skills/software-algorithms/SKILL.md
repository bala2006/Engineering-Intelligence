---
name: software-algorithms
description: "Use when selecting algorithms and data structures, optimizing complexity or handling streaming input and stable ordering."
metadata:
  domain: "software"
  triggers: "algorithm|algorithms|data structure|data structures|complexity|big o|top k|heap|sorting|ranking|single pass|dynamic programming"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Derive an algorithm from workload and guarantees

1. Write the input contract, output order, tie semantics, mutation rules and limits. Distinguish worst case, expected case and amortized bounds. Identify the dominant operation and whether the entire input can be stored or revisited.
2. Build a slow reference with direct semantics. Derive an invariant for the faster candidate and describe how each update preserves it. Count comparisons, allocations, indirection and full passes, including final output ordering.
3. Compare a simple contiguous representation, indexed structure and incremental summary where appropriate. Disqualify an attractive asymptotic bound if the needed operation is absent or memory exceeds the cap.
4. Differentially test against the reference on tiny exhaustive cases, skewed distributions and boundary sizes. Measure crossover points. If results diverge, shrink the input while preserving the violated property.

[Worked decision and verification](references/guide.md)
