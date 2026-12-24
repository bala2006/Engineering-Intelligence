---
name: mobile-release
description: "Validate signed mobile builds, in-place upgrades and staged delivery. Use when shipping an Android bundle, release APK, iOS archive or beta build."
metadata:
  domain: "mobile"
  triggers: "mobile release|android release|release apk|aab|app bundle|android deployment|ios deployment|testflight|play store|app store|release signing|mobile deployment|proguard|r8"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Prove the distributed mobile artifact

1. Record the source revision, lockfiles, build variant, identifiers, minimum runtime, version, signing identity and expected distribution channel. Inspect the existing installation and preserve user data. Use disposable devices or test accounts for upgrade rehearsals.
2. Build with production optimizations. Archive symbols and mapping files alongside the exact artifact digest. Separate compilation, signing, validation, installation, first launch, exercised flows and channel acceptance in the report.
3. For Android, check package and certificate continuity for the actual delivery channel. Distinguish the upload signature from signatures on delivered packages. For iOS, verify entitlements, team, provisioning and distribution method against the intended service environment.
4. Test a fresh installation and an in-place upgrade from a supported prior build. Exercise migrations, offline launch, authentication, deep links, background return and the most important purchase or data path in test mode.
5. Define rollout stop criteria and a forward repair plan. Hold distribution on data loss or unexplained launch failures. Obtain authority before external submission.

[Worked example and verification](references/guide.md)
