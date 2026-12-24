# An account summary with competing numbers

A billing view contains current balance, amount due, available credit and three dates in equally large cards. Users need to answer how much to pay and when.

## Make the decision visible

Place the amount due beside its due date and payment action. Keep remaining values in a labeled group. Preserve currency symbols, sign and full precision when space narrows. Use tabular numerals where the chosen font supports them and vertically aligned digits aid comparison. A single headline figure may benefit more from natural spacing.

Check the reading order in the accessibility tree. A visual column layout can separate a spoken value from its label. Verify that a negative balance or overdue status has text that survives grayscale rendering.

## Stress the typography

For a web text-spacing check, apply line height of 1.5 times the font size, paragraph spacing of 2 times, letter spacing of 0.12 times and word spacing of 0.16 times together where applicable. Check for overlap, clipped digits and hidden controls. Use these as override test values. Choose the default style independently.

Rehearse overdue, zero and unusually large amounts. Ask a reviewer to identify the action, amount and deadline without any visual hints.

## Identify the limiting dimension

If content clips only with a fallback font, examine font metrics and fixed heights. If the correct amount is visible but users choose the wrong figure, test grouping and wording before changing font size again. Compare these interventions on the same values, including an overdue amount larger than the current balance.

[W3C text spacing](https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html) · [W3C contrast minimum](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html)
