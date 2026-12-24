---
name: data-migrations
description: "Use when changing schema, running backfills or planning a reversible production data migration."
metadata:
  domain: "data"
  triggers: "schema migration|database migration|backfill|schema change|migrate data|expand contract|data migration|schema evolution"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Evolve stored data through mixed application versions

1. Inventory every reader, writer, replica, import and restore path. Profile nulls, malformed values, duplicates and data volume. Establish a rollback boundary and test restoration on a disposable copy before changing state.
2. Expand with a representation that old code tolerates. Deploy compatible readers and choose one authoritative write path. Estimate locks, replication lag and free storage from the target engine's behavior.
3. Backfill in resumable batches using immutable keys, checkpointing committed work. Guard against overwriting newer rows. Compare semantic values and counts per partition. Throttle on latency, lag and lock pressure.
4. Switch reads gradually. Remove old writes and fields only after old binaries, jobs and rollback windows have expired. If divergence appears, pause the switch and reconcile against the declared authority.

[Worked decision and verification](references/guide.md)
