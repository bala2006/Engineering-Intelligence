---
name: systems-concurrency
description: "Use when coordinating threads, shared state, synchronization, cancellation or concurrent work queues."
metadata:
  domain: "systems"
  triggers: "concurrency|concurrent|threads|multithreading|synchronization|mutex|atomic operations|lock free|thread safety|async cancellation|concurrent queue"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Design a concurrent protocol with a clear commit point

1. Map ownership, thread or executor affinity, mutable state and all transitions. Name the point where each operation takes effect. Identify required ordering, visibility and lifetime separately. A thread-safe container does not make a sequence of calls atomic.
2. Prefer single-owner message passing when work partitions naturally. Use a lock for a compound invariant with short bounded critical sections. Use atomics only with a documented memory-model argument and measured need.
3. Specify lock order, capacity, fairness, shutdown and cancellation before implementing. Avoid invoking unknown callbacks or blocking I/O under shared locks. Check reentrant calls and how waiters learn of terminal state.
4. Force overlap using barriers, manual executors or a controlled scheduler. Verify that no work is lost, duplicated or left waiting. Compare a serialized reference and inspect lock contention before weakening synchronization.

[Worked decision and verification](references/guide.md)
