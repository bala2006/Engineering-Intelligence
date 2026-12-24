---
name: mobile-android-state
description: "Design Android state ownership and restoration. Use when an Activity, Fragment or navigation destination loses data, repeats actions or resumes stale work."
metadata:
  domain: "mobile"
  triggers: "android|android lifecycle|activity recreation|process death|savedstatehandle|viewmodel|android navigation|application lifecycle|android state|activity lifecycle|android activity"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Restore an Android destination

1. Reproduce the exact boundary that loses state. Separate view recreation, configuration change, back stack removal, background process death and intentional task dismissal. Record the destination ID, account, selected item and last committed revision before each transition.
2. Assign each field the shortest sufficient lifetime. Keep transient drawing details with the view. Put screen logic in a model scoped to the right navigation owner. Save compact reconstruction keys for system recreation. Persist anything the product promises across a fresh launch in application storage.
3. Rebuild from durable facts before exposing actions. Validate the restored account and item, handle missing records explicitly and reject stale asynchronous completions. Give a commit its own identity so rebuilding the view cannot repeat it.
4. Observe only while the intended owner is active. Detach callbacks tied to a destroyed view. Check that one active screen produces one visible effect.
5. Exercise the boundaries separately. Capture the new process identity when claiming process recovery. On incompatible saved state, drop only the invalid transient keys and recover from storage.

[Worked example and verification](references/guide.md)
