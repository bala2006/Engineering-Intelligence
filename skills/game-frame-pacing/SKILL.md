---
name: game-frame-pacing
description: "Measure displayed frame cadence, cold-start stalls and rendering completeness. Use when optimizing a game for stable FPS or diagnosing stutter despite fast average times."
metadata:
  domain: "game"
  triggers: "fps|frame pacing|stutter|stuttering|game performance|game optimization|frame rate|framerate|frame time|frametime|shader compilation|shader cache|gpu bound|dropped frames"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Measure the slowest intervals a player sees

1. Fix a repeatable camera path, scene seed, build, render scale, display mode, frame cap, power state and workload. Establish cold-start and steady-state trials separately. Preserve user caches and saves by using isolated test profiles.
2. Capture simulation, CPU submission, GPU execution, present requests and actual displayed intervals where available. Correlate by frame identity and clock. Successful presents alone cannot establish smooth display or complete scene rendering.
3. Compare median, tail percentiles, maximum, deadline misses, longest consecutive miss run and startup time. Report sample count and measurement method. Flag unobservable display timing instead of substituting CPU loop rate.
4. Trace slow intervals to pipeline creation, asset residency, synchronization, execution cost or presentation queueing. Change one factor, then compare equivalent repeated runs. Keep visual quality and expected object coverage fixed.
5. Recheck prolonged sessions for thermal drift and memory growth. Reject apparent gains from omitted draws, hidden quality reduction or moving stalls into unreported startup time.

[Worked example and verification](references/guide.md)
