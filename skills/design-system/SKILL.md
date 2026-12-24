---
name: design-system
description: "Build a shared visual language and component contracts. Use when design tokens, themes or inconsistent component behavior make screens diverge."
metadata:
  domain: "design"
  triggers: "design system|design systems|design tokens|component library|ui kit|theme tokens|theming|dark mode|visual consistency|component variants|ui design|ui ux|visual design"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Consolidate shared interface decisions

1. Inventory the same task across several screens. Capture dimensions, state transitions, focus behavior, typography, icon placement and theme variants. Mark differences required by context separately from accidental drift.
2. Establish a small scale of primitive values and name semantic roles by usage. Give components a local alias only when consumers must be able to change that role independently. Check alias cycles, missing values and incompatible units during generation.
3. Choose one frequent component with observable behavior. Define content slots, controlled state, supported variants and invalid combinations. Prefer composition for independent elements. Split components when interaction or accessibility contracts differ.
4. Migrate one complete flow, including empty, pending, error, selected and disabled states. Preserve navigation, focus order, analytics and existing event semantics. Provide a reversible path while consumers migrate.
5. Compare the flow under each theme, larger text and narrow containers. Verify computed values and behavior at real call sites. Retire old definitions only after tracing all consumers.

[Worked example and verification](references/guide.md)
