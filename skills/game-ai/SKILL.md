---
name: game-ai
description: "Design and debug game agent behavior, sensing and navigation. Use when NPCs oscillate, fail to reach a target or consume excessive pathfinding time."
metadata:
  domain: "game"
  triggers: "game ai|npc|npcs|behavior tree|behaviour tree|utility ai|enemy ai|navigation mesh|navmesh|pathfinding|game agents|ai behavior|ai behaviour|steering behavior"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Trace one decision from perception to locomotion

1. Record a reproducible encounter with starting positions, navigation data version, random seed and simulation tick. Log the sensed facts, their age, selected goal, decision score, active action, requested path and achieved movement.
2. Use explicit states for small exclusive behaviors, a tree for interruptible priority sequences or utility scoring when several goals compete continuously. Specify tie-breaking, minimum commitment and conditions that must interrupt immediately.
3. Separate route availability from local steering. Test target projection, agent clearance, dynamic blockers, path completion tolerance and lost targets. Replan on meaningful invalidation and budget work across agents.
4. Give every long-running action success, failure, timeout and cancellation behavior. Release reservations for cover or interaction points when abandoning an action.
5. Replay unreachable targets, symmetric choices, blocked doors and crowds. Measure goal switches, progress, stuck duration and peak decision cost. Fix the earliest unstable input before smoothing the visible motion. Verify that the correction preserves urgent reactions to newly sensed threats.

[Worked example and verification](references/guide.md)
