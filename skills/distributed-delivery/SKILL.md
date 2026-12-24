---
name: distributed-delivery
description: "Use when handling idempotency, retries, message delivery, event ordering or transactional outboxes."
metadata:
  domain: "distributed"
  triggers: "outbox|idempotency|idempotent|idempotent retries|event delivery|at least once|event driven|message queue|deduplicate|distributed systems|retries"
  requires: "data-transactions"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Deliver a durable effect across unreliable boundaries

1. Draw commit, publish, consume and acknowledgment points. For each gap list the durable facts visible after a crash. Distinguish operation identity, delivery attempt and entity revision.
2. If state and pending message share a store, commit them together. Otherwise choose a durable workflow and reconciliation. Scope operation keys, compare payloads on reuse and retain outcomes through the promised retry interval.
3. At the receiver, apply the effect and record its message identity atomically where possible. If an external effect cannot join the transaction, require a provider guarantee or a queryable reconciliation path. Bound retries and surface unresolved items.
4. Verify duplicate, delayed, reordered and interrupted deliveries after restart. Count business effects separately from delivery attempts. Define ordering per entity and a repair path for missing revisions.

[Worked decision and verification](references/guide.md)
