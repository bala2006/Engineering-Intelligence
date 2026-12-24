---
name: mobile-offline-sync
description: "Design mobile offline reads, queued writes and conflict handling. Use when a device may disconnect, terminate midway through a write or edit stale data."
metadata:
  domain: "mobile"
  triggers: "offline first|offline editing|offline sync|sync queue|mobile sync|offline mode|offline writes|mobile outbox|conflict resolution|sync conflicts"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reconcile local edits with remote truth

1. Map what the user can see and change without a network. Specify which fields the device owns, which the service owns and how to label pending, failed and reconciled changes.
2. For offline editing, persist the local change and its queued operation atomically. Include account, stable operation identity, base revision and enough information to reconstruct intent. Preserve order only where operations depend on one another.
3. Classify failures before retrying. Bound transient retries with backoff and jitter. Pause on expired authorization. Surface validation errors for correction. Reconcile an unknown commit outcome before any unsafe repeat.
4. Choose merge rules per field. For coupled fields, reject conflicting edits as a unit. Retain deletions until all relevant consumers can distinguish them from missing data.
5. Interrupt before enqueue, after send and after server commit. Restart while offline, switch accounts and reconnect in a different order. Check visible state, durable queue size and logical operation count on both sides.

[Worked example and verification](references/guide.md)
