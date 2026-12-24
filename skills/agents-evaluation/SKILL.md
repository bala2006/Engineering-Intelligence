---
name: agents-evaluation
description: "Use when comparing agents, skills, routing rules or tool configurations using repeatable task outcomes and cost measurements."
metadata:
  domain: "agents"
  triggers: "agent evaluation|evaluate agents|benchmark agents|coding agent benchmark|skill effectiveness|agent benchmark|agent performance|agent experiment|skill regression"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Measure an agent intervention with paired trials

1. Define the decision, expected benefit, primary metric and guardrails before running. Freeze tasks, revisions, environment, tool permissions, model settings, budget and evaluator. Hold back unseen cases for the final decision.
2. Run both conditions on clean independent copies of the same tasks. Vary only the intervention. Balance run order and prevent outputs, caches and transcripts from crossing conditions. Track failures, timeouts, reruns and missing measurements separately.
3. Capture completion evidence, tests, regressions, resource costs and tool overhead. Use blinded review for subjective scores. Report which quantities are measured, estimated or unavailable.
4. Compare within-task differences and inspect discordant pairs. Check uncertainty and subgroup failures before promotion. A serious safety or correctness regression can invalidate a favorable average. Keep a rollback condition and the failing case for future evaluation.

[Worked decision and verification](references/guide.md)
