---
name: reasoning-framing
description: "Turn an ambiguous request into a testable outcome. Use when the problem is vague, a proposed fix seems premature or requirements conflict."
metadata:
  domain: "reasoning"
  triggers: "first principles|problem definition|clarify|requirements|ambiguous|real problem|frame the problem|figure out|problem solving"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Find the requirement behind the requested change

1. Write a one-line contrast between an observable outcome today and the outcome a specific actor needs. Separate facts, the reporter's explanation and the requested mechanism. Record an example input, time boundary and who observes success.
2. Inspect one real path from entry to outcome. Identify the constrained quantity such as time, state, bandwidth or permitted actions. Derive a lower bound from that quantity. If the proposed target violates it, surface the conflict before implementation.
3. Test whether the proposed mechanism would change the outcome even if it worked perfectly. Compare removing work, moving it off the critical path and making it faster. Prefer a reversible experiment that can eliminate a whole family of solutions.
4. Set a positive check, an exclusion and a guard against displacement of cost. If a missing fact changes ownership or creates irreversible risk, ask for it. Otherwise state the smallest reversible assumption and proceed.

[Worked decision and verification](references/guide.md)
