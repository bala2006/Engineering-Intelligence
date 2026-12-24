---
name: ops-incidents
description: "Use during a reliability incident to quantify impact, coordinate mitigation, verify recovery and produce actionable follow-up."
metadata:
  domain: "ops"
  triggers: "incident response|production outage|service outage|incident commander|on call|postmortem|incident management|mitigation|service degradation|incident timeline"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reduce impact while preserving a reliable timeline

1. Establish who is affected, which operation fails, when the impact started and how it differs from baseline. Record timestamps with time zones. Distinguish customer impact, system symptoms and unverified causes.
2. Declare severity using the local process. Assign coordination, operations and communications responsibilities. Keep one decision log and one owner for production changes. Obtain authorization for external communications and operational actions.
3. Compare rollback, traffic reduction, feature isolation and failover by time to benefit, reversibility and risk to data. Prefer a bounded intervention with an independent success signal. Record observed changes before stacking another intervention.
4. Verify recovery across affected populations and a representative traffic interval. Check backlog, duplicate work, delayed effects and risk of recurrence. Preserve sanitized evidence for a review with testable corrective actions.

[Worked decision and verification](references/guide.md)
