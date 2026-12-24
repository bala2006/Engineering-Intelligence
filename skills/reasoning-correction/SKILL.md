---
name: reasoning-correction
description: "Use when a fix fails, a plan stalls, a previous claim is challenged or a deliverable contradicts a successful check."
metadata:
  domain: "reasoning"
  triggers: "self correction|self-correction strategy|still broken|wrong result|reassess|failed fix|recover|doesn't work|mistake|try again"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Recover when the evidence changes

1. Pause further mutation. Capture the failed observation, current diff, last known good state and any user edits since then. Identify which claim is contradicted and which results remain valid.
2. Check identity before logic. Compare checkout, build, configuration, input, time window and artifact identity. Verify that the check exercises the changed path by introducing a reversible negative control in isolation.
3. Compare a wrong diagnosis, an incomplete implementation and an invalid measurement. Pick the cheapest observation that distinguishes them. If a retry could duplicate effects, inspect durable state first.
4. Retract the unsupported claim, retain evidence, restore only your own bad change when safe and rerun the original acceptance check plus a neighboring case. Record why the first check missed the failure and strengthen it.

[Worked decision and verification](references/guide.md)
