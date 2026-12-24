---
name: security-controls
description: "Use when implementing secure coding controls, scoped access decisions, validation or defensive security tests."
metadata:
  domain: "security"
  triggers: "security testing|secure coding|authorization|access control|permissions model|input validation|least privilege|security controls|security tests|database permissions|application permissions"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Turn an authorization policy into executable safeguards

1. Start with the approved policy, trusted identity source and resource owner. Write a decision table for subject, action, resource scope, lifecycle and required conditions. Resolve undefined cases conservatively with the policy owner.
2. Make enforcement part of the authoritative operation. Choose an existing shared policy mechanism or a narrow operation-specific guard. Keep data validation, authorization and user feedback distinct. Use established parameterized storage interfaces for data values.
3. Validate syntax and business meaning before state changes. Recheck conditions that can change during execution at the commit boundary. Avoid trusting presentation state or client-provided role declarations.
4. Test documented allowed and denied cases with synthetic local principals. Check return shape, unchanged state on denial, audit reason and normal access after approved changes. See [authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) and [input validation](https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html).

[Worked decision and verification](references/guide.md)
