---
name: data-transactions
description: "Use when enforcing relational constraints, choosing database isolation or diagnosing inconsistent transactions."
metadata:
  domain: "data"
  triggers: "database|databases|transaction|transactions|isolation|deadlock|serializable|atomicity|write skew|postgresql|concurrent writes"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Protect database invariants under concurrent writes

1. Write the invariant over committed rows and the exact set read before each write. Inspect schema constraints, transaction boundaries, connection handling and isolation in the deployed engine. Identify effects that cannot roll back.
2. Construct two overlapping transactions with explicit read and commit points. Check lost updates, phantoms and write skew independently. A single-thread test cannot establish concurrency safety.
3. Prefer declarative constraints when expressive. Compare conditional updates, locking a stable owner row and serializable transactions with bounded full retries. Choose a consistent lock order and minimize time inside the transaction.
4. Verify the schedule using independent connections to the real engine. Force conflicts and interruption. Count durable effects after recovery. Consult the engine's versioned guarantees, such as [PostgreSQL isolation](https://www.postgresql.org/docs/current/transaction-iso.html).

[Worked decision and verification](references/guide.md)
