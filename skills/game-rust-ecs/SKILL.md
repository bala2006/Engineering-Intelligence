---
name: game-rust-ecs
description: "Design Rust game systems around borrowing, scheduling and staged world changes. Use when a Rust ECS query conflicts, parallel execution changes results or entity handles go stale."
metadata:
  domain: "game"
  triggers: "rust game|rust engine|rust ecs|bevy|ecs query|rust game loop|rust renderer|rust gamedev|entity commands|deferred commands"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Resolve ownership conflicts in Rust systems

1. Write each system's read set, write set, event outputs and required ordering. Include global resources, parent-child links and changes deferred to a later stage. Identify which data must come from the same simulation snapshot.
2. Narrow broad mutable borrows to the actual fields or components. If entity groups are disjoint, express that using the framework's supported query constraints. Confirm the version's rules for conflicting access.
3. For genuine feedback loops, gather immutable intents, resolve conflicts in a defined order and apply mutations in a separate phase. Immediate writes are simpler when order is meaningful and execution can remain serial.
4. Validate entity identity when applying delayed commands. Define handling for despawned targets and duplicates. Avoid hiding a scheduling dependency behind a global lock or runtime borrow check.
5. Replay a fixed command stream under different worker counts and entity insertion orders. Compare sorted events and state at phase boundaries. On divergence, isolate the first unordered writer or unstable tie-breaker.

[Worked example and verification](references/guide.md)
