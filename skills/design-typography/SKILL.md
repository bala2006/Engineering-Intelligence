---
name: design-typography
description: "Establish readable hierarchy from real content and layout constraints. Use when typography, density, contrast or competing emphasis obscures the main action."
metadata:
  domain: "design"
  triggers: "visual hierarchy|typography|text spacing|font scale|type scale|line height|font size|contrast ratio|text contrast|readability|content hierarchy"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Build hierarchy around reading order

1. Name the primary question, next decision and supporting details. Read the document without decoration. Correct the order and heading structure before changing color, weight or spacing.
2. Assign a small set of text roles. Choose size, weight, line height and spacing together using the actual fonts, fallback fonts and scripts. Inspect numerals, ascenders, accents and multiline labels. Align related values and separate independent groups.
3. If everything competes for attention, remove redundant emphasis. If a critical status is hard to identify, pair a distinct label or shape with color. Ensure links and controls remain distinguishable.
4. Measure contrast against the rendered background in each state. For web WCAG AA, check normal text at 4.5 to 1 and qualifying large text at 3 to 1, accounting for the criterion's exceptions.
5. Exercise user text spacing, zoom, large type and long translations. Replace clipping with reflow or expandable details, then verify the task remains understandable without color.

[Worked example and verification](references/guide.md)
