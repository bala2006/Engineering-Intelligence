---
name: testing-flakes
description: "Investigate intermittent tests and order-dependent failures. Use to separate product races, environmental drift and unstable assertions."
metadata:
  domain: "testing"
  triggers: "flaky test|flaky tests|flakiness|intermittent test|test order|nondeterministic test|nondeterministic tests|test isolation|passes on retry|fails in parallel"
  requires: "debugging-root-cause"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Turn intermittent failure into a controlled comparison

1. Preserve failed and passing attempts at the same revision. Capture seed, test order, worker count, time zone, clock source, dependency versions, resource limits and the earliest differing event. Keep first-attempt outcomes separate from retries.
2. Replay in isolation, after the same predecessors, serially and with original parallelism. Reduce predecessors while preserving order if the failure depends on prior state. If only parallel runs fail, separate shared fixtures from real concurrent product behavior.
3. Replace arbitrary waits with a deterministic trigger, completion signal or controlled clock. Keep bounded timeouts for deadlocks and report pending state on timeout. Reset mutable resources at their actual owner.
4. Repeat the failing schedule and normal suite under the same conditions. Report attempts and failures before and after. If containment is necessary, record an owner, expiry and visible nonblocking run. Never count a quarantined test as passing.

[A flaky suite with a frozen clock](references/guide.md)
