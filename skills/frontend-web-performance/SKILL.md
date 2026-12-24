---
name: frontend-web-performance
description: "Diagnose browser loading, interaction latency and layout instability. Use when Core Web Vitals, bundle cost, a slow first view or unresponsive interactions affect a web application."
metadata:
  domain: "frontend"
  triggers: "frontend performance|web performance|core web vitals|lcp|inp|cls|largest contentful paint|interaction to next paint|layout shift|bundle size|slow page|long task|browser rendering|page speed"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Optimize the browser phase that delays the user

1. Select one route and interaction from representative field evidence. Segment by device, cache state, navigation type and connection. Reproduce with a production build and stable test conditions. Keep lab traces distinct from field percentiles.
2. For a slow largest contentful paint, identify the actual candidate in the trace. Separate initial response time, resource discovery delay, transfer and render delay. Prioritize the dominant phase instead of preloading every large resource.
3. For a slow interaction, separate input delay, event processing and presentation delay. Inspect long tasks, forced layout and expensive rendering. Defer optional work while preserving immediate feedback and correct ordering.
4. For layout instability, inspect which region changed size before the visible shift. Reserve predictable dimensions for media, embeds and fallback UI. Check font metrics and late insertions.
5. Compare repeated runs and field trends under the same segmentation. Report absolute change, sample size and trade-offs in bytes, CPU, memory and correctness. Revert work that merely transfers delay to another critical action.

[Worked example and verification](references/guide.md)
