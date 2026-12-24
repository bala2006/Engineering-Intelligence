---
name: repository-release
description: "Plan version increments, build immutable artifacts, stage rollouts and verify rollback for software releases."
metadata:
  domain: "repository"
  triggers: "release management|publish package|release candidate|versioning|semantic versioning|semver|changelog|release notes|release branch|release pipeline|cut a release|rollback plan"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Release the verified artifact

1. Identify the previous published version, exact candidate revision, support matrix and repository versioning policy. Compare public behavior, configuration, schema and persisted state. Classify compatibility from a consumer's perspective before choosing a version.
2. Build from a clean pinned environment. Record inputs, tool versions, artifact digest and provenance. Inspect archive contents, license notices and entry points. Test fresh installation and upgrade from the oldest supported version using the actual packaged artifact.
3. Define rollout stages, adoption and health denominators, observation windows, stop thresholds and an owner for recovery. If readers cannot consume newly written data, prepare a compatible transition or forward recovery before rollout.
4. Confirm destination and publishing authorization. Promote the same verified bytes where possible. Retrieve the published artifact through the intended consumer path, compare its identity and smoke-test it. Distinguish a successful upload from a healthy rollout.

[Mixed-version deployment decision](references/guide.md)
