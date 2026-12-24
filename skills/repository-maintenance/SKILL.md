---
name: repository-maintenance
description: "Evolve an existing repository contract safely. Use for deprecations, dependency updates, compatibility fixes and cleanup across versions."
metadata:
  domain: "repository"
  triggers: "repository maintenance|maintenance release|backward compatible|backwards compatibility|deprecation|deprecationwarning|legacy key|dependency update|upgrade dependencies|remove dead code|configuration migration|technical debt"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Change a contract without stranding consumers

1. Inventory current readers, writers, public defaults, persisted examples and supported versions. Search scripts, generated clients and documented usage. Distinguish lack of internal callers from evidence that external consumers have migrated.
2. Write a behavior table covering old input, new input, both, neither, invalid data and repeated application. Define units, conflict handling and error types. Establish a baseline from the last supported release.
3. Prefer one canonical internal representation and translate at the boundary. Keep compatibility wrappers narrow, observable and removable. For dependency upgrades isolate lockfile churn, explain transitive changes and exercise optional features.
4. Run old and new fixtures against the candidate. Verify that diagnostics identify the caller and avoid exposing values. Publish migration examples, an explicit removal criterion and a recovery path. Delete compatibility code only after confirming those conditions.

[Migrating a public configuration field](references/guide.md)
