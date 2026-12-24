---
name: game-cpp-lifetime
description: "Control C++ lifetime across frame arenas, jobs and GPU handoff. Use when game objects outlive their owner, references become invalid or level unloading fails."
metadata:
  domain: "game"
  triggers: "c++ game|c++ engine|cpp engine|game c++|frame allocator|frame arena|entity lifetime|resource lifetime|c++ renderer|dangling reference|level unload"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Establish C++ ownership across frames

1. Inventory creation, storage, borrowing, publication and destruction for one resource. Include queued lambdas, pointer views, container growth, asynchronous uploads and render commands. Draw the last possible use on each execution timeline.
2. Prefer a single owning object with deterministic cleanup when scope is sufficient. Use stable handles with generation validation for references that may outlive an entity. Use shared ownership only for genuinely independent lifetimes and inspect cycles.
3. Separate removal from reclamation. Stop new work, detach or invalidate lookups, drain dependent CPU jobs and retire GPU resources only after their final use completes. Verify any thread-affinity requirements for destruction.
4. Treat arena reset and container relocation as invalidation boundaries. Copy compact immutable command data when ownership transfer is cheaper than a complex lifetime protocol.
5. Force reallocation, unload during an upload and reuse an entity slot. Check instrumented builds and live resource counts across cycles. If an error disappears after a global wait, investigate the missing lifetime edge before accepting that wait.

[Worked example and verification](references/guide.md)
