---
name: reasoning-investigation
description: "Use when investigating unfamiliar tools, conflicting guidance, undocumented behavior or version-sensitive APIs."
metadata:
  domain: "reasoning"
  triggers: "research|investigate|uncertain|unfamiliar technology|verify documentation|official docs|api version|technical uncertainty"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Resolve a technical uncertainty with a discriminating experiment

1. State the exact question and what decision each possible answer changes. Inspect the installed version, build flags, platform and source path actually used. Separate a public guarantee from a behavior merely observed once.
2. Check the matching official reference, release notes, implementation and local callers. Track source URL or path, version, date and relevant condition. When sources disagree, check whether a wrapper or feature flag changes the effective contract.
3. Construct the smallest probe with opposing predictions and a control that must fail if the probe is disconnected. Run with representative inputs and the target build mode. Keep it local and reversible.
4. When evidence is incomplete, bound the claim to the observed version, isolate the uncertain behavior and define the next check. Do not introduce a dependency solely because an example mentions it.

[Worked decision and verification](references/guide.md)
