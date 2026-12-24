---
name: reasoning-decomposition
description: "Use when planning a migration, decomposing a large feature or coordinating milestones with uncertain dependencies."
metadata:
  domain: "reasoning"
  triggers: "decompose|decomposition|plan|planning|implementation plan|break down|incremental|milestones|roadmap|complex feature"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Deliver complex work in independently verifiable slices

1. List externally visible behaviors and the constraints that must survive every intermediate revision. Trace each behavior to its state owner and consumers. Draw dependencies between outcomes, including rollout order and irreversible writes.
2. Choose a thin slice that crosses the riskiest boundary with real inputs. A preliminary spike wins when one unknown can invalidate the entire approach. Give it a stop condition and keep experimental code isolated.
3. For each slice record prerequisites, one responsible owner, a check executable now and an undo path. Sequence readers before incompatible writers. Parallelize only after contracts and integration fixtures exist.
4. After every slice rerun the first acceptance check. Replan when an invariant fails or a prerequisite changes. Remove temporary bridges only after observing that old readers and queued work have drained.

[Worked decision and verification](references/guide.md)
