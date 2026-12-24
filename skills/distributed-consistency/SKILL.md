---
name: distributed-consistency
description: "Use when designing replicated services, handling partitions or resolving stale distributed reads."
metadata:
  domain: "distributed"
  triggers: "replication|replica lag|eventual consistency|quorum|distributed lock|leader election|partition tolerance|read your writes|consistency model"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Choose a consistency guarantee people can observe

1. Define which operations must agree, who observes them and for how long staleness is acceptable. Separate single-key ordering, cross-key transactions, session guarantees and global visibility.
2. Map leadership, replication acknowledgments, read targets and failover rules. Trace a write acknowledged just before isolation of the leader. Check what prevents a stale owner from publishing later.
3. Compare authoritative reads, a session revision floor and explicitly stale views. During a partition decide per operation whether to wait, reject, degrade or queue. Check the store's actual guarantees before relying on quorum arithmetic.
4. Test delayed replicas, leadership changes, stale clients and rejoining nodes in isolation. Log operation intervals and revisions. Check histories against the stated model and verify convergence after repair.

[Worked decision and verification](references/guide.md)
