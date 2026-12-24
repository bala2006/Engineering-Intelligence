---
name: design-forms
description: "Design resilient input, validation and recovery flows. Use when a form loses progress, duplicate submissions occur or users cannot resolve errors."
metadata:
  domain: "design"
  triggers: "form validation|form design|input validation ui|form accessibility|checkout form|multi step form|error summary|error recovery ui|form ux|web form|input field|email input|submit button|form label"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Make form failures recoverable

1. Map the user's goal to the smallest necessary set of fields. Distinguish mandatory data from optional refinements and values computed by the service. Explain unfamiliar constraints before entry.
2. Choose validation timing by cost and certainty. Validate simple syntax when enough input exists. Delay disruptive checks until blur or submission. Treat remote checks as provisional and preserve final service-side validation.
3. Connect each error to its field and give a concrete corrective action. For multiple errors across sections, provide a focusable summary with links. Use concise announcements and retain all safe values during correction.
4. Model editing, submitting, uncertain outcome, rejected and confirmed states. Prevent concurrent submission. If the service might have committed, check operation status before retrying a consequential action.
5. Exercise keyboard submission, stale validation replies, server-only errors, network interruption and back navigation. Verify relevant errors clear after correction and the user can recover without starting over. Keep sensitive values out of logs and unapproved persistence.

[Worked example and verification](references/guide.md)
