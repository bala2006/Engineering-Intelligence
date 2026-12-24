---
name: repository-documentation
description: "Write verifiable setup guides, API examples, operating procedures and migration notes for the version readers actually use."
metadata:
  domain: "repository"
  triggers: "documentation|readme|runbook|getting started|quickstart|migration guide|document the api|installation guide|contribution guide|developer guide"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Turn a procedure into a reproducible check

1. Name the reader, starting state, target release and success signal. Separate first installation from upgrade, reference lookup and incident recovery. Choose one primary path per procedure.
2. Trace every command, flag, environment variable and output to the shipped implementation. Distinguish shell syntax, working directory, prerequisites and default values. Keep examples deterministic and free of user data, credentials and privileged assumptions.
3. State what each state-changing operation touches and how to inspect the result. Put irreversible effects before the command. Include a failure branch with a discriminating check and safe recovery.
4. Execute the published steps from a clean temporary directory against the documented artifact. Test a path with spaces, a repeat invocation and a likely error. Validate links and snippets, then record unsupported systems and the event that should trigger revalidation.

[Walkthrough for an offline installer](references/guide.md)
