---
name: ops-infrastructure
description: "Use when changing declarative infrastructure, reviewing a deployment plan, resolving configuration drift or transferring resource ownership."
metadata:
  domain: "ops"
  triggers: "infrastructure as code|IaC|terraform|pulumi|cloudformation|configuration drift|state locking|infrastructure plan|declarative infrastructure|terraform state"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reconcile desired configuration with actual ownership

1. Identify the target account, environment, region, state backend, workspace, provider versions and approval boundary. Compare desired declarations, tracked state and observed resources. Protect plans and state as sensitive artifacts.
2. Classify every planned change as creation, update, replacement, removal or ownership transfer. Inspect indirect changes through dependencies. Stop on unexplained replacement of persistent storage, public exposure or resource movement across accounts.
3. Separate identity-preserving refactors from functional changes. Choose a documented move or import mechanism when the physical resource must survive. Keep one writer per state. Replan after drift, concurrent changes or a failed operation.
4. Apply only within approved scope. Verify actual resource IDs, availability, dependent bindings, billing impact and a second plan. Record rollback conditions and any change that cannot be reversed from configuration alone.

[Worked decision and verification](references/guide.md)
