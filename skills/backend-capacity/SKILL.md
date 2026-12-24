---
name: backend-capacity
description: "Use when building backend services, sizing worker pools, controlling backpressure or enforcing deadlines."
metadata:
  domain: "backend"
  triggers: "backend|backpressure|worker pool|rate limit|timeouts|connection pool|overload|queue depth|deadlines|service latency"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Keep work bounded when demand exceeds capacity

1. Follow a request through queues, workers, connection acquisition and downstream calls. Measure arrivals, completions, active work, abandonment and time spent waiting separately. Check whether a timeout actually stops downstream work.
2. Derive a concurrency estimate from steady throughput times mean residence time in consistent units. Compare it with CPU, memory, connections and downstream quotas. Treat it as a diagnostic estimate, not a safe peak limit.
3. Choose bounded admission, a durable queue or immediate rejection based on whether delayed work retains value. Propagate a decreasing deadline. Reserve capacity for recovery and prevent retries from multiplying across layers.
4. Replay bursts followed by quiet periods. Measure tail latency, rejection fairness, queue age, expired work and time to recover. If adding workers shifts contention to the database, restore the previous cap and reduce time holding the resource.

[Worked decision and verification](references/guide.md)
