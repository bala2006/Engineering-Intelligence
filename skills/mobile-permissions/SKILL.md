---
name: mobile-permissions
description: "Design least-access mobile permission flows. Use when runtime grants, limited selection, settings changes or revoked access affect a feature."
metadata:
  domain: "mobile"
  triggers: "runtime permission|android permissions|ios permissions|permission denial|camera permission|permission prompt|location permission|mobile permissions|runtime permissions|android permission|ios permission|photo permissions"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Handle permission changes at the feature boundary

1. Identify the exact data, action and duration the feature needs. Compare a system picker, share sheet or delegated action against direct resource access. Check platform version, target level, manifest or usage descriptions and supported fallback on each platform.
2. Model available, restricted, requestable, waiting, limited, granted and denied states using signals the platform actually exposes. Avoid guessing whether another prompt is possible from a single flag.
3. Request access from an explicit user action. Explain the immediate purpose, retain the draft and prevent double taps from launching parallel prompts. Continue unaffected work if the user declines.
4. Recheck access when returning from settings and at use. A grant can change between those events. Handle access errors without discarding unrelated work or repeatedly sending users to settings.
5. Verify first use, denial, limited selection, revocation, interrupted selection and successful retry on relevant OS versions. Record which paths required a physical device. Keep sensitive content out of diagnostic logs.

[Worked example and verification](references/guide.md)
