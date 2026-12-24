---
name: architecture-decisions
description: "Use when designing a system, comparing architectures or deciding whether to split an existing service."
metadata:
  domain: "architecture"
  triggers: "architecture|architectural|system design|architecture decision|trade offs|monolith|microservices|adr|service boundaries|redesign"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Choose an architecture under real constraints

1. Follow one request, one write and one recovery through actual components. Mark owners of invariants, trust boundaries, failure domains and release cadence. Ask what changes together and who is on call when a boundary fails.
2. Express quality attributes as scenarios with thresholds. Reject designs that breach hard constraints before weighting convenience. Compare the smallest change, a stronger local boundary and a separately deployed component on the same workload.
3. Locate the hardest promise to reverse, often a published contract or stored representation. Prototype the riskiest assumption using realistic data. Include migration, operations, monitoring and failure recovery in the cost.
4. Record the decision, strongest rejected alternative, supporting measurement, rollout, reversal and the observation that should reopen it. Test one unavailable component and one mixed-version deployment.

[Worked decision and verification](references/guide.md)
