---
name: game-rendering
description: "Trace missing geometry, incorrect passes and render graph dependencies. Use when a renderer submits frames with missing draws, black output, incorrect depth or inconsistent image contents."
metadata:
  domain: "game"
  triggers: "renderer|render graph|render pass|missing draws|dropped draws|black frame|draw call|draw calls|depth buffer|deferred rendering|graphics pipeline|game rendering|gpu rendering|3d rendering|rendering pipeline"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Find the first incorrect rendering stage

1. Freeze the camera, scene, animation tick, resolution and quality settings. Capture a known expected object and a failing frame. Record whether the frame reached display separately from whether the object contributed visible samples.
2. Follow the object through extraction, visibility, level selection, batching, pipeline availability and submission. Track instance IDs across merged draws. Require a reason for every omission, including pending pipeline compilation or missing streamed data.
3. If the draw exists, inspect vertex inputs, transforms, clipping, winding, viewport, scissor, sample mask, depth, stencil, blending and target writes. Examine the intermediate attachment before post-processing.
4. If the intermediate is correct, trace later consumers, clears, resolves and resource reuse. Compare declared render graph reads and writes with actual shader access. Restrict diagnostic overrides to one variable at a time.
5. Replay cold and warm starts across multiple camera paths. Require expected object coverage, correct final pixels and acceptable timings. Remove diagnostic overrides and rerun before accepting the fix.

[Worked example and verification](references/guide.md)
