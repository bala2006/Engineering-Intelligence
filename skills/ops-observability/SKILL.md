---
name: ops-observability
description: "Use when designing reliability objectives, telemetry or alerts that distinguish user-visible failures from internal noise."
metadata:
  domain: "ops"
  triggers: "SRE|observability|service level objective|SLO|SLI|error budget|burn rate|telemetry|distributed tracing|alert fatigue|monitoring|on call alert"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Measure outcomes before tuning alerts

1. Name an eligible user operation and its success boundary. Define denominator, good events, time window, exclusions, population and minimum sample size. Distinguish logical requests from attempts. Account for cancelled requests and failures before application instrumentation.
2. Measure the outcome near the user's boundary. Track throughput, latency, errors and saturation. Use bounded dimensions for aggregate metrics. Correlate traces and sanitized logs through scoped identifiers instead of putting per-request IDs in metric labels.
3. Set a reliability objective and calculate acceptable loss. Page when recent and sustained budget consumption both require urgent action. Create slower follow-up signals for gradual deterioration. Monitor missing data separately.
4. Replay a known incident, a successful interval, a traffic drop and a telemetry outage. Verify detection, clearing, ownership and a useful next action. Track ingestion cost and sampling bias after rollout.

[Worked decision and verification](references/guide.md)
