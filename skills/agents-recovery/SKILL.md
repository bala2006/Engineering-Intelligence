---
name: agents-recovery
description: "Use when a tool call fails, an agent loop repeats without progress, or an interrupted action has an unknown result."
metadata:
  domain: "agents"
  triggers: "agent recovery|tool failure|tool timeout|agent loop|stuck agent|retry budget|partial execution|failed tool|execution recovery|resume task"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reconcile unknown effects before retrying

1. Freeze dependent writes. Preserve the operation ID, scope, sanitized input digest, last confirmed checkpoint and error category. Determine whether the action was never submitted, rejected, accepted, completed or left uncertain.
2. For an uncertain outcome, query durable state or operation history first. A transport failure alone cannot establish whether an effect occurred. Continue from the first missing step. Stop for human reconciliation when an irreversible action remains ambiguous.
3. For confirmed failures, distinguish transient capacity errors from invalid inputs, missing authority, unsupported capabilities and unmet prerequisites. Use bounded retries with provider guidance for transient failures. Change approach or repair prerequisites for deterministic failures.
4. Stop when successive attempts provide no new evidence. Protect user progress, release resources the agent owns and verify unaffected outputs. Record unresolved effects and the exact evidence needed to resume.

[Worked decision and verification](references/guide.md)
