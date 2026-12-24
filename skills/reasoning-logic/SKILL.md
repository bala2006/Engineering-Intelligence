---
name: reasoning-logic
description: "Use when proving correctness, resolving contradictory observations or identifying a hidden assumption in a technical argument."
metadata:
  domain: "reasoning"
  triggers: "logical reasoning|invariant|invariants|prove correctness|proof|counterexample|contradiction|necessary condition"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Test a claim against its weakest boundary

1. Translate the claim into a predicate over concrete inputs, state and time. State whether it must hold always, eventually, or only after a successful operation. List the conditions the contract actually guarantees.
2. Distinguish necessary from sufficient conditions. For each implication, construct a case where the premise holds but the conclusion could fail. Use the smallest state space with two actors, an empty set, repeated values or one interrupted step.
3. For stateful work, check initialization, every permitted transition and completion separately. Pair safety with progress. A system that never acts can satisfy an exclusion rule while being useless.
4. If evidence conflicts, compare sampling windows, units, versions and identities before discarding either observation. Turn a confirmed counterexample into a regression case. Delimit the range checked by enumeration and any assumptions left for a proof.

[Worked decision and verification](references/guide.md)
