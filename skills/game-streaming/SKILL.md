---
name: game-streaming
description: "Plan level streaming and memory residency under movement and loading pressure. Use when an open world stalls, missing geometry appears at speed or a scene exceeds resource budgets."
metadata:
  domain: "game"
  triggers: "world streaming|level streaming|open world|world partition|asset streaming|texture streaming|resource residency|vram budget|lod streaming|streaming budget|pop in|level loading"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Budget streaming by deadline and residency

1. Record one traversal through the busiest boundary. Track request time, storage read, decode, upload, collision readiness, visibility and retirement for each region. Separate compressed bytes, CPU staging memory and actual device residency.
2. Estimate lead distance from speed and measured end-to-end readiness latency. Include abrupt turns, teleports and delayed requests. Prioritize collision and interaction dependencies before cosmetic detail. Reserve an explicit recovery path when movement outruns content.
3. Compare fixed spatial cells against dependency-based loading. Small cells reduce wasted content but add churn and request overhead. Large shared dependencies can defeat spatial unloading. Inspect references keeping cold regions alive.
4. Apply bounded queues and backpressure at the actual bottleneck. Use different load and unload thresholds to reduce oscillation. Retire old assets only after all readers finish.
5. Rehearse fast traversal, reversal, repeated boundary crossings and a constrained-memory profile. Verify collision continuity, proxy coverage, peak residency, discarded work and worst frame time. Investigate growing post-traversal memory before widening prefetch.

[Worked example and verification](references/guide.md)
