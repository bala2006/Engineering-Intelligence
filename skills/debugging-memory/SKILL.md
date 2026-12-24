---
name: debugging-memory
description: "Investigate memory growth, allocation spikes, ownership mistakes and resource exhaustion in a local application using reproducible workloads."
metadata:
  domain: "debugging"
  triggers: "memory leak|memory leaks|memory error|memory errors|out of memory|heap growth|retained memory|allocation spike|memory corruption|dangling reference|double free|heap snapshot|rss growth|memory pressure"
  requires: "debugging-root-cause"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Distinguish live memory from reserved capacity

1. Reproduce under a bounded synthetic workload. Capture process and runtime limits, build mode, input size and concurrency. Mark warm-up, steady operation, peak allocation and quiescence after cleanup. Keep heap captures private because they may contain application data.
2. Separate live objects, reserved allocator pages, mapped files, native buffers, device allocations and resource handles. Track retained growth per completed operation as well as peak bytes. Avoid adding overlapping counters.
3. If live memory grows, compare retained ownership paths across two equivalent checkpoints. If occupancy stabilizes but peaks exceed budget, examine duplicate buffers and concurrent work. For a lifetime diagnostic, follow creation, transfer, last use and cleanup through success, cancellation and exceptions.
4. Repair ownership or bound admission at the responsible layer. Repeat the same workload and measure post-cleanup growth, high-water mark, throughput and latency. Verify that cleanup cannot run twice or while another consumer still needs the resource.

[Separating a thumbnail cache from a leak](references/guide.md)
