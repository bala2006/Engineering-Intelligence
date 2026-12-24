---
name: game-animation
description: "Coordinate skeletal animation, gameplay movement and state transitions. Use when root motion, blend trees, animation graphs or inverse kinematics produce sliding and popping."
metadata:
  domain: "game"
  triggers: "skeletal animation|character animation|animation tree|animation graph|animation blending|root motion|inverse kinematics|foot sliding|blend tree|animation retargeting|animation state machine|game animation"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Separate pose evaluation from movement authority

1. Capture a transition with skeleton, root transform, collision shape and contact markers visible. Label local, model and world spaces. Compare the imported clip in isolation with the runtime result at matching normalized times.
2. Choose the authority for world displacement. For controller-driven movement, match stride to measured velocity. For root-driven movement, pass desired displacement through collision handling and reconcile the achieved motion. Avoid applying root displacement twice.
3. Examine clip phase, blend weights, transition interruption, additive reference pose and bone masks. Align recurring contacts before adjusting transition duration. Define which events remain valid when clips overlap or are cancelled.
4. Apply procedural corrections after verifying the base pose. Limit reach and blend corrections out when targets disappear. Disable individual layers to identify the earliest discontinuity.
5. Replay turns, stalls, slopes, variable speed and interrupted actions. Measure world-space foot drift during planted intervals, joint discontinuities, duplicated events and controller divergence. Compare with gameplay tolerances and preserve responsiveness.

[Worked example and verification](references/guide.md)
