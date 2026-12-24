---
name: architecture-evolution
description: "Use when strangling a legacy subsystem, replacing a provider or moving traffic while preserving state."
metadata:
  domain: "architecture"
  triggers: "legacy system|incremental migration|strangler|replace a service|rewrite|cutover|dual write|shadow traffic"
  requires: "architecture-decisions"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Replace a component without a flag day

1. Inventory callers, stored formats, background readers and operational jobs. Identify the last point where the old implementation can still recover all accepted writes. Put metrics at that seam before moving traffic.
2. Capture representative inputs and normalize only deliberately unstable fields. Compare a wrapper over existing behavior with extraction behind a narrow interface. Prefer the seam with a single source of truth and a reversible routing choice.
3. Shadow side-effect-free reads first. For writes, choose one authority, emit a durable record for propagation and reconcile revisions. Independent writes to two stores require an explicit partial-failure strategy.
4. Advance by stable cohorts. Stop on unexplained divergence, lost data or a missed recovery budget. Keep the previous reader and replay path until retention and old clients permit retirement.

[Worked decision and verification](references/guide.md)
