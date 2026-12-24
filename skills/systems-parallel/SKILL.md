---
name: systems-parallel
description: "Use when parallelizing a CPU workload, designing thread pools or deciding how to split shared work."
metadata:
  domain: "systems"
  triggers: "parallel computing|parallelism|parallelize|multicore|cpu architecture|simd|false sharing|cache locality|vectorization|cpu cache"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Choose a decomposition that scales

1. Measure serial time by phase, data size and dependency. Estimate the speedup ceiling from the serial fraction before adding threads. Check core quotas, cache working set, bandwidth and the runtime's actual parallel execution model.
2. Partition independent output ranges to keep writes local. Compare fixed blocks for uniform work with dynamic scheduling for irregular tasks. Tune grain size against dispatch cost and stragglers. Include merge and synchronization time.
3. Inspect memory layout and access order. Prefer predictable contiguous traversal for vector kernels. Check false sharing and competing thread pools. Preserve reduction order when reproducibility is part of the result.
4. Sweep worker count, chunk size and input distribution against a single-worker reference. Track throughput, tail time, utilization and memory traffic. Stop at the simplest configuration near the plateau.

[Worked decision and verification](references/guide.md)
