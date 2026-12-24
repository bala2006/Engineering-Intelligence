---
name: backend-caching
description: "Use when adding caches, investigating stale reads or preventing stampedes."
metadata:
  domain: "backend"
  triggers: "cache|caching|cache invalidation|stale data|ttl|cache key|cache stampede|cdn"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Make freshness a testable cache contract

1. Identify the authoritative read, transformations and all inputs that alter visibility or content. Define tolerable staleness separately for a changed value, a deletion and revoked access. Exclude data that cannot meet the required boundary.
2. Estimate reuse, object sizes, miss cost and skew. Compare eliminating expensive reads, request-local memoization and shared caching. Include invalidation traffic, serialization time and failure behavior.
3. Define a key with schema version and relevant scope. Choose expiration, revision keys or ordered invalidation. Bound concurrent fills and wait time. Ensure a delayed old fill cannot replace a newer value.
4. Test cold start, concurrent misses, invalidation during a read, cache outage, absent entries and maximum-size eviction. Measure origin load and user-visible freshness alongside hit ratio.

[Worked decision and verification](references/guide.md)
