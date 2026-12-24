---
name: mobile-flutter
description: "Diagnose Flutter widget identity, lifecycle and frame costs. Use when Dart state goes stale, scrolling stutters or platform integration behaves differently on device."
metadata:
  domain: "mobile"
  triggers: "flutter|dart|flutter widgets|flutter lifecycle|flutter jank|listview.builder|buildcontext|statefulwidget|flutter performance|flutter app"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Trace Flutter state across rebuilds

1. Reproduce with the same route, data volume, device orientation and build mode. Use widget tests for deterministic state transitions and a profile build on hardware for frame timing.
2. Map each subscription, controller and pending result to its owner. On replacement, detach the previous source before attaching its successor. On disposal, release resources and invalidate pending results. A mounted check cannot detect a result that belongs to an older query on the same screen.
3. Inspect keys within the relevant sibling list and the constraints passed through each layout. Prefer lazy construction for large collections. Avoid restarting network requests from a build method.
4. Separate UI work from raster work. Profile repeated transformations and layout when the UI thread is late. Inspect oversized decodes, clipping, layers and paint when raster work dominates.
5. Verify rapid input, navigation away and back, rotation and background resume. Revert optimizations that preserve stale data or trade stutters for unbounded memory.

[Worked example and verification](references/guide.md)
