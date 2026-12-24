---
name: systems-memory
description: "Use when reducing peak memory, managing buffers, tuning allocators or diagnosing retention."
metadata:
  domain: "systems"
  triggers: "memory management|memory budget|peak memory|working memory|buffer pool|allocator|heap pressure|memory usage|out of memory|zero copy"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Budget memory by ownership and lifetime

1. Capture peak resident memory, live allocations and reserved capacity over phases including startup, steady load, cancellation and teardown. Distinguish runtime-managed, native, mapped and device memory. Keep units and process boundaries explicit.
2. Estimate simultaneous lifetimes from input size, expansion factor, queue depth and concurrency. Compare the estimate with traces. A rising live set suggests retention. Flat live bytes with growing residency suggests fragmentation, caching or mapped pages.
3. Choose streaming, reuse or compact storage based on ownership. A slice can retain a whole backing buffer. A pool needs a maximum retained size and an explicit release path. Limit concurrency before relying on emergency cleanup.
4. Repeat a large-small workload cycle. Verify peak, post-idle floor, allocation rate and throughput together. Include partial failures and instrument cleanup paths. Reverse a change if memory moves to a different unmeasured process.

[Worked decision and verification](references/guide.md)
