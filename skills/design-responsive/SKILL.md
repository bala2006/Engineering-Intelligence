---
name: design-responsive
description: "Adapt layouts to available space, input and content. Use when a page overflows, a split pane collapses or mobile and desktop views need a coherent structure."
metadata:
  domain: "design"
  triggers: "responsive|responsive design|responsive layout|breakpoints|reflow|adaptive layout|container queries|mobile layout|horizontal overflow|tablet layout|split pane|responsive ui|responsive web|css layout|horizontal scrolling"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Choose layout transitions from content

1. Sketch the content order independent of columns. Mark mandatory actions, intrinsic minimum sizes, flexible regions, safe insets and scroll ownership. Include the keyboard, navigation rail, browser zoom and side panels in the available-space calculation.
2. Shrink each actual container until the first meaningful failure. Derive breakpoints from the space required by its children, gaps and padding. Recheck with translations, large type, trailing actions and real media aspect ratios.
3. Prefer wrapping or intrinsic sizing for gradual changes. Switch structure when side-by-side information becomes unusable. Keep inherently two-dimensional content in a bounded scroll area with visible affordances.
4. Preserve selected record, reading position and focus across transitions. If controls move into an overflow menu, retain their names, discoverability and keyboard access.
5. Sweep widths continuously, including one unit either side of every breakpoint. Verify zoom, landscape, keyboard appearance and touch input. Fix the first overflowing ancestor before hiding overflow or forcing text smaller.

[Worked example and verification](references/guide.md)
