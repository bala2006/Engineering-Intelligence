---
name: architecture-modeling
description: "Use when modeling domain entities, designing state machines or replacing contradictory flags with explicit transitions."
metadata:
  domain: "architecture"
  triggers: "domain model|domain driven|state machine|state transition|aggregate|business rule|entity modeling|invalid state"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Assign invariants to the right owner

1. Collect valid and invalid histories from use cases, tests and persisted rows. Identify the identity that survives edits and the facts that can be recomputed. Separate facts known now from events that may arrive later.
2. Build a transition table with current state, command, guard, next state, durable effects and repeat behavior. Resolve impossible combinations before defining types. Split orthogonal lifecycles when their product creates meaningless states.
3. Place each immediate invariant where all inputs are controlled together. For cross-owner consequences choose explicit pending states and reconciliation. Distinguish a retried command from a new intent with identical values.
4. Test every legal edge plus illegal entry, stale command, duplicate completion and interrupted transition. If a migration encounters an unreachable state, preserve evidence and define repair semantics before mapping it.

[Worked decision and verification](references/guide.md)
