# A dashboard embedded in a narrow pane

A record list needs 280 CSS pixels and a details view needs 420. The gutter takes 24 and the host applies 16 on both sides. At least 756 pixels of outer width are required for this particular two-pane arrangement. Confirm how the layout engine treats borders and scrollbar space before encoding that threshold.

## Choose what collapses

A wide laptop viewport can still leave only 600 pixels after navigation and inspector panels. Use the panel's available width where the host supports it. Below the threshold, show the list or selected detail as a single view. Keep a clear return action that restores the previous row and scroll position.

At 755, 756 and 757 pixels, verify that selecting a row, resizing and returning never produces duplicate panels or a hidden active control. Repeat with a long unbroken identifier. Allow safe wrapping or give the value its own accessible inspection affordance.

## Verify narrow operation

For ordinary vertically scrolling web content, test reflow at a width equivalent to 320 CSS pixels. If a diagram genuinely needs two dimensions, confine navigation to that region. Confirm surrounding labels, filters and actions remain available without page-wide horizontal scrolling.

## Check a misleading fix

Hiding page overflow may silence a horizontal-scroll assertion while clipping the last action. Tab through all controls near the threshold. Confirm every focused control is inside the visible region or brought into view by its intended scroll owner.

[W3C reflow guidance](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html)
