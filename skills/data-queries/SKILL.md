---
name: data-queries
description: "Use when diagnosing slow queries, choosing indexes or eliminating excessive database round trips."
metadata:
  domain: "data"
  triggers: "sql|slow query|slow queries|query plan|indexing|database index|n+1|query optimization|join performance"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Tune SQL with plans and representative distributions

1. Capture the exact query shape, bind types, row counts, skew and calls per user action. Separate network, pool wait, planning, execution and client decoding. Use sanitized examples across common and rare values.
2. Inspect estimates before collecting actual execution in a safe environment. Execution-based analysis can run the statement. Look for the first major estimate divergence, repeated inner scans, spills and unnecessary rows crossing the wire.
3. Compare changing the access pattern, refreshing statistics, reducing selected columns and adding an index that supports filters and order. Account for storage, write amplification and maintenance windows.
4. Check data equivalence including duplicates, nulls and ordering. Compare warm and cold behavior and concurrent write cost. If improvement is confined to one popular parameter, investigate plan selection across the whole distribution.

[Worked decision and verification](references/guide.md)
