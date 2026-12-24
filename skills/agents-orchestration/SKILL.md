---
name: agents-orchestration
description: "Use when an agent must coordinate an execution graph, budget tool calls, or resume a workflow under dependency and resource constraints."
metadata:
  domain: "agents"
  triggers: "agent orchestration|orchestration|agent workflow|workflow graph|tool budget|agent planning|autonomous agent|autonomous agents|task orchestration"
  requires: "reasoning-decomposition"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Schedule work around dependencies and limits

1. Give each step a stable ID, required inputs, read and write sets, external effects, completion evidence and estimated cost. Connect prerequisite results to consumers. Mark budgets for time, requests and context. Reserve capacity for final integration and rollback.
2. Start only ready steps. Prefer the longest remaining dependency chain when the deadline matters. For uncertain feasibility, test the assumption that could invalidate the most work first. Limit simultaneous jobs per shared resource.
3. Record each transition from pending to running to verified, blocked or failed. On a scope change invalidate affected descendants. Reuse independent verified outputs only if their inputs still match.
4. Join results against one revision. A successful child process without its required output remains unverified. Finish with observed outcomes for each acceptance criterion and an explicit list of skipped or blocked steps.

[Worked decision and verification](references/guide.md)
