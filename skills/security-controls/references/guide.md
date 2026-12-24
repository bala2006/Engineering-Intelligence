# Approve a workspace invitation

A policy allows a current workspace administrator to approve a pending invitation for the same workspace. A suspended workspace permits no approvals. Translate those statements into a table before choosing an enforcement location.

Use a trusted actor context and load the invitation's authoritative workspace. Keep workspace state and membership checks close to the transition from pending to approved. A shared decision function makes policy examples easy to test. A conditional storage transition protects mutable preconditions from becoming stale. If policy and resource live in separate services, agree on the decision's validity period and how revocation takes effect.

Create synthetic fixtures for an active administrator, ordinary member, suspended workspace, expired invitation and an unavailable policy provider. Assert both the decision and durable effects. Confirm that denied requests produce no membership or notification and that allowed repetitions obey the documented idempotency rule.

A UI that hides the button improves clarity but cannot own this guarantee. If the decision function passes tests while the committed result disagrees, trace whether a stale snapshot was used. Repeat with a deterministic state change between decision and commit.
