---
name: frontend-hydration
description: "Reconcile server-rendered HTML with the browser's first render. Use when hydration mismatches, wrong event targets or rerendered server content affect a web application."
metadata:
  domain: "frontend"
  triggers: "hydration|hydrate|hydrateroot|hydration mismatch|server rendering|server side rendering|ssr|server rendered|client rendering|react hydration|streaming html|next.js"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Locate the earliest server and browser disagreement

1. Reproduce with a production build, recorded URL, data revision, locale, time zone, cache state and feature flags. Identify the framework version, rendering mode and actual hydration boundary. Separate full document loads from client navigation.
2. Compare response HTML, the parsed DOM before application code runs and the first client output. Account for streaming boundaries and legal parser corrections. A mismatch appearing before client code suggests markup structure or an intervening transform.
3. Trace divergent text, attributes, child order and IDs to their inputs. Check clocks, randomness, environment checks and data refetches. Prefer a shared deterministic initial snapshot. Defer genuinely browser-specific behavior to an explicit enhancement phase.
4. Keep responsive presentation in CSS when markup can remain shared. For a client-only island, budget placeholder dimensions and the loss of initial functionality. Avoid broad warning suppression.
5. Test direct load, reload and navigation with slow scripts and varied locales. Require working events, preserved early user input, stable focus and no unexplained recoverable errors.

[Worked example and verification](references/guide.md)
