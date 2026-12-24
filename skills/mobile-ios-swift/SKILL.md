---
name: mobile-ios-swift
description: "Manage Swift and SwiftUI state, actor isolation and scene transitions. Use when iOS navigation, app suspension or delayed work leads to stale UI or lost edits."
metadata:
  domain: "mobile"
  triggers: "ios|swift|swiftui|uikit|mainactor|app suspension|scenephase|ios lifecycle|swift concurrency|ios app"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Protect Swift state across suspension points

1. Inventory the deployment target, Swift language mode, observation mechanism and scene model. Find the actual owner of each editable field. Distinguish identity attached to a view, a scene, a shared account and durable storage.
2. Keep UI mutations on the intended isolated context. Identify every suspension point where another task can change the account, selection or document revision. Revalidate those inputs before committing a result.
3. Tie disposable work to the view or scene that consumes it. Keep durable operations in a longer-lived owner and persist recovery data before the OS can suspend the application. Treat cancellation as an expected outcome.
4. If multiple windows can edit the same object, define conflict detection and a recovery action. Keep drafts isolated until the product explicitly merges them.
5. Test slow completion, cancellation, repeated navigation, backgrounding and relaunch. Verify on a device for hardware-dependent behavior. If restoration fails, expose a recoverable draft and preserve the last committed version.

[Worked example and verification](references/guide.md)
