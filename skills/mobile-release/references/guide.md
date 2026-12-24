# An upgrade builds successfully and fails at launch

A release candidate contains a storage migration and a serialization change. A debug installation succeeds on a clean emulator. Existing users carry drafts encoded by the previous release.

## Construct a four-cell experiment

| Build | Empty storage | Seeded previous release |
| --- | --- | --- |
| Diagnostic | Establish functional behavior | Isolate migration logic |
| Optimized | Exercise packaged dependencies | Exercise migration under production optimization |

Prepare separate compatible signing and application identities for each upgrade pair. Preserve the actual old schema, relevant preferences and representative draft values. Record an opaque fixture identifier with expected record counts. Avoid production personal data.

A failure confined to optimized upgrades suggests a packaged dependency, transformed metadata or a path unique to migration. Decode the stack with symbols from the matching artifact. Narrow the failing path with one diagnostic change at a time. Restore production settings and rerun the full matrix before recommending release.

## Hold the rollout safely

Retain the previous artifact and migration fixture. Verify that old readers can understand any data already written before considering rollback. Where schemas are incompatible, prepare a forward-compatible repair. A local package passing these checks still leaves store processing and distributed installation unverified.

## Separate packaging from code execution

A rejected in-place installation never reached migration code. Compare package identifiers, signing history, supported device variants and version ordering first. If a channel signs delivered packages differently from a local artifact, obtain a compatible test build through the approved channel. Removing the old app destroys the very upgrade path under investigation.

[Android app signing](https://developer.android.com/studio/publish/app-signing) · [Apple beta and release distribution](https://developer.apple.com/documentation/xcode/distributing-your-app-for-beta-testing-and-releases)
