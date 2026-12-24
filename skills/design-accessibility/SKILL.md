---
name: design-accessibility
description: "Verify interactive accessibility with real input sequences. Use when keyboard navigation, focus management, screen readers or semantic roles are part of a change."
metadata:
  domain: "design"
  triggers: "accessibility|a11y|wcag|screen reader|aria|keyboard navigation|focus management|focus trap|accessible dialog|voiceover|talkback|tab order"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Test whether a person can complete the interaction

1. Define the task from entry to confirmation or cancellation. List interactive elements with expected name, role, state, value and activation behavior. Start from native semantics where possible and inspect the resulting accessibility tree.
2. Traverse with keyboard alone in both directions. Check visible focus, coherent order, escape paths, intentional focus containment and restoration. Verify sticky headers and overlays never obscure the active item.
3. Exercise a representative assistive technology and browser or device pairing. Test labels, dynamic errors, live status changes and orientation. Record exact versions and any untested combinations.
4. For gesture-only actions, supply an equivalent control. Check large text, reduced motion, forced colors, target separation and non-color cues. Make decorative content silent without hiding interactive descendants.
5. Repeat the complete task with delayed responses and failure states. Automate stable semantic checks, then retain manual tests for announcements, timing and practical navigation. If focus disappears, identify which transition removed its owner.

[Worked example and verification](references/guide.md)
