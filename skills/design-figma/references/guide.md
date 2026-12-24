# A fixed-width mockup becomes a reusable invoice row

The desktop frame shows an icon, invoice title, status label, amount and trailing actions. The title happens to occupy 280 pixels. A second frame shows that the amount stays aligned while titles wrap.

## Recover constraints

Measure the leading icon, inter-item gaps, padding and action group across both frames. Compare instance overrides against the shared component and inspect variable aliases for theme-dependent colors. Use fixed space for controls with known hit areas, flexible title space and intrinsic sizing for amounts. At narrow widths, move secondary details below the title when the visible content no longer fits.

Absolute placement matches one screenshot cheaply. A layout based on the observed alignment rules survives larger amounts and localization. Pick the latter unless the design represents intentionally fixed artwork.

## Debug the overlay comparison

Capture a known invoice at the reference dimensions. A uniform horizontal displacement suggests container padding or scale. Drift increasing by row suggests line-height or gap accumulation. Isolated glyph differences suggest font substitution or rendering.

Correct the earliest diverging parent and repeat. Require intact totals, one reachable action per row, correct action identity after sorting and no overlap at intermediate widths.

[Figma node properties](https://developers.figma.com/docs/rest-api/file-node-types/)
