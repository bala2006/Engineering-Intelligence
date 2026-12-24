---
name: design-figma
description: "Translate a Figma design into responsive product code. Use when implementing frames, component variants, auto layout, design variables or design-to-code handoff."
metadata:
  domain: "design"
  triggers: "figma|design to code|design specs|figma variables|figma component|auto layout|figma mockup|design handoff|figma frame|mockup implementation"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reconstruct the design contract before coding

1. Record the approved file version, frame, component instance, variable mode, viewport and asset permissions. If only a screenshot is available, label inferred measurements and missing interactions. Inspect existing application components and navigation.
2. Trace each region to a component or a content-specific layout. Map auto layout orientation, spacing, wrapping, minimum sizes and resizing behavior to the host framework. Distinguish a deliberately anchored overlay from an incidental coordinate in one frame.
3. Compare a shared variant, local composition and a new primitive. Extend a shared component only when the same semantics and behavior recur. Preserve project conventions, accessibility and live data bindings.
4. Implement one end-to-end flow. Fill absent states using documented product behavior and flag unresolved decisions. Use licensed source assets, verify font availability and keep controls as operable elements.
5. Compare captures with matching content, scale and fonts. Diagnose structural offsets before tuning colors or antialiasing. Repeat between supplied breakpoints, with long text and in every required interaction state.

[Worked example and verification](references/guide.md)
