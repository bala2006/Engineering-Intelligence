# Renaming a managed store without replacement

A team extracts a storage declaration into a reusable module. The first plan shows deletion at the old address and creation at the new one. A reviewer notices the display names match, but the service holds customer data. Treat the proposed replacement as a failed acceptance check until ownership and lifecycle are understood.

Record the existing resource's stable provider ID, location, consumers, retention obligations and last tested restore point. Compare the old and new declarations after resolving provider defaults. A module's region default can change an immutable property. In that case a state-address move cannot preserve the proposed new configuration. Separate the refactor from any migration decision.

For an address-only change, use the documented mapping facility supported by the installed tool and backend. Rehearse in an isolated environment. Confirm that the new address refers to the original provider ID and the resulting plan contains no deletion, recreation or unrelated update. Recheck dependent policy bindings and service reads after the authorized operation.

If state locking fails, identify the active operation before continuing. Respect the backend's coordination mechanism. For Terraform, backend support varies. An abandoned lock needs the documented ownership and recovery procedure. [Terraform state locking](https://developer.hashicorp.com/terraform/language/state/locking)

**Failure exercise** — simulate a network interruption after the provider accepts an update. Reconcile the actual state before planning a retry. Reapplying a stale plan can compound drift. Keep provider operation IDs and sanitized diffs in the review record. Reverting the configuration can restore a declaration but cannot recover deleted objects.
