---
name: repository-review
description: "Review a change for behavioral defects and regressions. Use for pull requests, patch reviews and independent verification of claimed fixes."
metadata:
  domain: "repository"
  triggers: "code review|review this pr|pull request|review the diff|review my code|review changes|verify the fix|review findings|review this patch"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Review for consequences

1. Pin the base and proposed revisions. Compare the intended branch changes from their common ancestor and inspect the integration result separately if the target advanced. Check rename detection, generated outputs and omitted binary artifacts.
2. Restate the behavior promised to each affected caller. Prioritize irreversible writes, concurrency boundaries, default values, error handling and mixed-version operation. Follow removed checks to their replacement. Look for tests that assert an implementation detail while the public contract changes.
3. For each suspected regression, produce a reachable input, trace it through the changed code and show the observable consequence. Compare with the base under the same configuration. Check whether an upstream invariant excludes the case.
4. Report findings in consequence order. Give a changed location, precondition, expected and actual behavior, confidence and a narrow verification suggestion. Separate preexisting issues, design questions and untested risks from demonstrated regressions.

[Reviewing a plausible pagination fix](references/guide.md)
