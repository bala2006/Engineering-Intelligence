---
name: ops-disaster-recovery
description: "Use when designing backup retention, planning regional failover, or proving recovery objectives through an isolated restore drill."
metadata:
  domain: "ops"
  triggers: "disaster recovery|backup restore|backups|restore drill|recovery point objective|recovery time objective|RPO|RTO|point in time recovery|regional failover|failback"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Prove recoverability from an independent copy

1. Define the failure scenario, affected data, consistency boundary, maximum tolerable data loss and maximum interruption. Map each required dependency including identity, configuration, artifacts, recovery credentials and downstream event consumers.
2. Choose restore, standby or replicated recovery based on measured objectives, cost and correlated failure risks. Protect independent historical versions against propagation of corruption. Inventory retention, access controls, ownership and restoration order.
3. Restore to an approved isolated environment with writes to live systems and external notifications disabled. Capture start time, restored checkpoint and progress through provisioning, validation and routing rehearsal.
4. Verify referential integrity, business totals, sample transactions and application compatibility. Establish one authoritative writer before any authorized cutover. Rehearse failback and reconcile late writes. Report measured recovery time and actual loss window against both objectives.

[Worked decision and verification](references/guide.md)
