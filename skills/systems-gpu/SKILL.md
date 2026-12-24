---
name: systems-gpu
description: "Use when optimizing GPU compute, device transfers, kernel dispatch, memory bandwidth or accelerator occupancy."
metadata:
  domain: "systems"
  triggers: "gpu architecture|gpu compute|gpu kernel|cuda|compute shader|gpu memory|gpu optimization|device transfer|occupancy|accelerator"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Decide whether a GPU kernel improves the full workload

1. Draw the host preparation, transfer, dispatch, execution, synchronization and readback timeline. Confirm which device executes each operation. Compare synchronized end-to-end time against the best available CPU path with equivalent precision.
2. Estimate useful arithmetic per byte moved. Compare attainable memory bandwidth and compute throughput for the selected data type. Determine whether launch overhead, memory access, divergence or arithmetic dominates before tuning thread counts.
3. Evaluate keeping data resident, combining adjacent operations, rearranging memory and overlapping independent transfers. Include additional scratch space, register pressure and new synchronization obligations. Occupancy alone is an incomplete objective.
4. Test odd sizes and boundary tiles against an independent reference. Measure warm and cold behavior, numerical error, device memory and completed work. Consult the target platform guide, such as [CUDA best practices](https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html).

[Worked decision and verification](references/guide.md)
