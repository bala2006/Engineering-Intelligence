---
name: game-engine-loop
description: "Design engine phases, fixed-step scheduling and frame handoff. Use when a game engine changes behavior with frame rate, stalls under load or mixes simulation and presentation."
metadata:
  domain: "game"
  triggers: "game engine|game loop|fixed timestep|fixed time step|engine architecture|engine lifecycle|fixed update|simulation tick|game development|ecs|entity component system|fixed step|time accumulator"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Define who owns time and world state

1. Map input sampling, command ingestion, simulation, event publication, animation, visibility, rendering and presentation. Label each with its clock, thread, permitted mutations and consumers. Find the engine's existing extension points before introducing a scheduler.
2. Use fixed steps for systems that need consistent integration intervals. Use elapsed presentation time for cosmetic interpolation. Assign each input edge to a tick so it survives frames containing zero updates and fires once across multiple updates.
3. Define overload behavior explicitly. A bounded catch-up loop protects responsiveness. Dropping time changes simulation progress and can violate synchronization with peers. For authoritative ticks, lower optional work or recover from an authoritative snapshot.
4. Publish stable snapshots to readers. Apply structural edits at known phase boundaries and invalidate interpolation after a teleport or world change.
5. Replay identical tick-stamped commands at different render rates and after a forced stall. Compare state at matching ticks, input counts, backlog and displayed latency. Diagnose the first divergent tick before tuning presentation.

[Worked example and verification](references/guide.md)
