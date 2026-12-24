---
name: design-motion
description: "Design transitions with purposeful timing and predictable interruption. Use when UI animation, reduced motion, gesture-driven transitions or frame pacing affect interaction."
metadata:
  domain: "design"
  triggers: "ui animation|ui animations|motion design|microinteraction|microinteractions|reduced motion|page transition|page transitions|transition animation|interaction animation|spring animation|animated ui"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Design an interruptible transition

1. State the information carried by movement. Use spatial continuity to connect a source and destination, a short emphasis to confirm a change, or no movement when the state is already obvious.
2. Draw the resting states and name the authoritative interaction state. Define input ownership, accessibility exposure and focus while entering, exiting, reversing and cancelling. Avoid making essential behavior depend on receiving an animation completion event.
3. Choose a gesture-driven transition for direct manipulation. Use a timed curve for predictable duration or a spring when retaining velocity matters. Respect reduced-motion preferences by preserving the information through a stable alternative.
4. Trace rendering on a representative device. Separate repeated layout, oversized paint, compositing and input delays. If surface caching helps timing, measure its memory cost.
5. Interrupt at multiple progress points, resize during movement and toggle preferences between interactions. Verify no jumps, duplicate actions, orphaned overlays or invisible hit targets. Fall back to immediate state changes when the transition cannot complete reliably.

[Worked example and verification](references/guide.md)
