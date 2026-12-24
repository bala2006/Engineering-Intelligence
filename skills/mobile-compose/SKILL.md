---
name: mobile-compose
description: "Trace Jetpack Compose identity, effects and rendering phases. Use when a composable reorders incorrectly, repeats effects or stutters under scroll."
metadata:
  domain: "mobile"
  triggers: "jetpack compose|composable|lazycolumn|recomposition|remembersaveable|compose ui|compose performance|android compose|launchedeffect|compose layout|compose animation|compose screen"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Debug a Compose screen by phase

1. Record a profileable build on a representative device with fixed data. Correlate slow frames with composition, layout, drawing and unrelated main-thread work. Separately capture semantic state before and after reorder or rotation.
2. Map item identity from the data source through the lazy container, local state and asynchronous effects. Key by stable domain identity. Include the inputs that invalidate an effect, and arrange cleanup when its owner leaves.
3. If composition dominates, move expensive repeated transformations to a suitable owner and pass only the necessary state. If a value changes location or paint alone, read it during layout or drawing where supported. Avoid writing to state already read in the same composition.
4. If the GPU dominates, inspect overdraw, image size and compositing layers before restructuring state. Keep only changes tied to a measured bottleneck.
5. Replay the same scroll, reorder and navigation. Compare frame distributions and verify focus, expansion and clicks still belong to the same records. Revert caches with incomplete invalidation.

[Worked example and verification](references/guide.md)
