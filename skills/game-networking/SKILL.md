---
name: game-networking
description: "Reconcile predicted game movement with authoritative simulation. Use when multiplayer players rubber-band, replay inputs twice or experience visible correction under latency."
metadata:
  domain: "game"
  triggers: "multiplayer|game networking|networked movement|client prediction|client side prediction|server reconciliation|rollback netcode|lag compensation|network interpolation|rubber banding|networked game"
  requires: "game-engine-loop"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Separate prediction, authority and presentation

1. Specify the authority for movement, interactions and outcomes. Record input sequence, simulation tick, last acknowledged command, authoritative state and client prediction. Use the same timing contract for original execution and replay.
2. For local input, compare immediate prediction with waiting for confirmation. Predict actions whose consequences can be corrected. For remote entities, buffer snapshots and interpolate where added delay is acceptable. Bound extrapolation when updates stop.
3. On authoritative correction, restore the corresponding historical state and replay only newer commands in order. Include velocity, movement mode, contact state and timers. Deduplicate cosmetic effects on replay.
4. Smooth small visual corrections separately from authoritative collision. Reset stale history at teleports, respawn and world transitions. If the required history has expired, request or apply a complete resynchronization.
5. Test controlled delay, loss, duplication, reordering and sudden disconnect. Measure correction distance, convergence time, history size and duplicate effects. Trace the first divergent command before hiding error with longer interpolation.

[Worked example and verification](references/guide.md)
