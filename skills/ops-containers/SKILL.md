---
name: ops-containers
description: "Use when diagnosing container health, designing orchestration policies or rolling out a workload under capacity constraints."
metadata:
  domain: "ops"
  triggers: "container orchestration|Kubernetes|k8s|container deployment|Docker|pod restart|readiness probe|liveness probe|rolling deployment|container image|pod eviction|docker compose"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Preserve service capacity through a container rollout

1. Inspect image identity, runtime user, entrypoint, configuration sources, workload ownership and deployment revision. Reproduce startup with comparable resource constraints. Measure cold start, steady-state working set, peak memory, throttling and shutdown duration.
2. Distinguish successful initialization, ability to serve traffic and a fault where restart helps. Design separate probes with bounded work. Avoid restart loops caused by shared dependency outages.
3. Compute minimum healthy capacity during rollout and resource demand from overlapping old, new and terminating instances. Check placement constraints, failure domains, quotas and disruption settings. Include in-flight requests and queue leases in graceful shutdown.
4. Deploy an authorized small cohort. Compare errors, tail latency, restart counts and saturation by revision. Halt on regression. Verify the previous image can still consume current data before rolling back.

[Worked decision and verification](references/guide.md)
