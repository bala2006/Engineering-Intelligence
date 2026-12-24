---
name: frontend-async-state
description: "Coordinate browser requests, optimistic edits and UI lifetimes. Use when asynchronous data arrives out of order, route changes leak work or an optimistic rollback discards newer edits."
metadata:
  domain: "frontend"
  triggers: "async ui|async state|optimistic update|optimistic updates|optimistic ui|stale response|stale requests|request cancellation|abortcontroller|useeffect|react state|client cache|data fetching|frontend state|react|react rendering|react hooks|frontend"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Keep browser state aligned with current intent

1. Identify the source of truth for URL, server records, transient edits and derived presentation. Write the cache key from every input that changes the response, including the relevant account scope. Avoid storing independent copies of derived values.
2. Choose the concurrency rule per action. Latest intent usually wins for search. Ordered writes require sequencing or explicit version preconditions. Independent page reads may merge by stable identity. Record this rule before adding cancellation.
3. Scope requests, listeners and timers to their owner. Cancel superseded work where supported. Check request identity again before committing results, errors or loading flags. A cancelled browser request may have reached the service.
4. For optimistic updates, track pending operations individually. Reconcile authoritative responses and reapply surviving local intent. Avoid restoring a whole stale snapshot over newer edits.
5. Control completion order in tests. Navigate, change account, abort, fail and retry under delayed responses. Assert visible records, request counts, focus, pending state and cleanup after unmount.

[Worked example and verification](references/guide.md)
