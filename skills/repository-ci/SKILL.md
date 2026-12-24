---
name: repository-ci
description: "Diagnose failed CI jobs, reproduce runner differences and improve reliable build pipelines without concealing failures."
metadata:
  domain: "repository"
  triggers: "ci|continuous integration|github actions|ci pipeline|failing job|build failure|workflow failed|ci failure|pipeline failed|runner image|flaky build"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reproduce the failing job

1. Record the run, attempt, exact tested revision, event type, matrix cell and first failing step. Distinguish a failed prerequisite from dependent jobs that were skipped or canceled. Summarize the earliest actionable diagnostic with private data removed.
2. Compare with a nearby passing run. Check runner image, toolchain resolution, lockfile, working directory, permissions, environment, services, cache restore and artifacts. Keep untrusted contributions isolated from privileged workflows.
3. Reproduce the command under the closest available configuration. Vary one plausible cause at a time. Compare a cold run and a cache hit before changing retry policy or resource limits. If only hosted runners reproduce the problem, add narrowly scoped redacted diagnostics.
4. Verify the fix on the failing cell and adjacent matrix cells. Confirm required jobs ran, exit codes propagated and artifacts were produced from the intended revision. A skipped test or successful rerun alone cannot establish a fix.

[Cold builds and stale artifacts](references/guide.md)
