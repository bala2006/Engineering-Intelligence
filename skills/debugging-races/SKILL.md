---
name: debugging-races
description: "Diagnose ordering failures in asynchronous callbacks, concurrent updates, stale completions and deadlocks using explicit event schedules."
metadata:
  domain: "debugging"
  triggers: "race condition|race conditions|data race|deadlock|lost update|stale completion|out of order|callback race|stale callback|concurrency bug|thread safety issue|intermittent hang"
  requires: "debugging-root-cause"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reproduce the missing ordering guarantee

1. Record only the events needed to distinguish schedules. Include operation identity, state owner, generation, task or thread, wait target and completion. A timestamp alone cannot establish synchronization between independent workers.
2. Write the required ordering as observable constraints. Identify where an operation becomes visible and which state must change together. Separate unsynchronized memory access from logical races that occur even on a single event loop.
3. Force the suspect interleaving with barriers, a controlled executor or manually completed futures. Run the opposite order as a control. For a hang, inspect a wait graph across successive snapshots and distinguish a cycle from starvation or slow external work.
4. Choose one state owner, a bounded critical section or a conditional update that preserves the invariant. Recheck after suspension. Verify duplicate callbacks, cancellation, timeout, reentry and shutdown without holding locks across external callbacks.

[A completion that overwrites newer work](references/guide.md)
