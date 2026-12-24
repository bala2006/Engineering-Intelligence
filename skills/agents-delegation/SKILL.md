---
name: agents-delegation
description: "Use when splitting work across agents or reviewing parallel contributions that share files, interfaces, budgets or tools."
metadata:
  domain: "agents"
  triggers: "multi agent|multi-agent workflow|parallel agents|delegate|delegation|subagents|subagent|agent coordination|agent team|parallel work"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Establish one owner per shared decision

1. Partition by independently verifiable outcome. Write a short assignment with input revision, permitted reads and writes, forbidden side effects, expected artifact, acceptance check and return format. Include the policy and only the relevant skill paths.
2. Assign a single owner for shared contracts, generated files and final integration. Give other workers stable fixtures. Use isolated worktrees when builds or generated outputs overlap. For a shared directory, reserve disjoint files and coordinate revisions before editing.
3. Keep a record of outstanding workers, remaining budget and dependencies. Communicate contract changes promptly. Cancel or redirect redundant work without removing another worker's changes.
4. Inspect each returned diff and reproduce important checks on the combined revision. Separate reported success from independently verified results. Resolve conflicts against the acceptance criteria and retain unresolved dissent when evidence is incomplete.

[Worked decision and verification](references/guide.md)
