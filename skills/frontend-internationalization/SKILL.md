---
name: frontend-internationalization
description: "Implement localized web content, directionality and formatting. Use when language switching, plural rules, right-to-left layouts or time zones change browser output."
metadata:
  domain: "frontend"
  triggers: "i18n|l10n|localization|internationalization|localisation|rtl|right to left|bidirectional text|locale|translation|translations|plural rules|intl|language switch"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Preserve meaning across locales and direction changes

1. Identify language, region, writing direction, time zone, calendar and currency independently. Determine their sources and fallback order. Distinguish a date without time, a local appointment and a globally defined instant before formatting.
2. Externalize complete messages with named placeholders. Use the project's plural and selection mechanism. Keep canonical numbers, identifiers and instants separate from rendered strings. Avoid parsing presentation text back into business values.
3. Set meaningful language and direction at the appropriate document or region boundary. Prefer logical layout properties. Isolate unknown-direction inline values and review directional icons individually. Preserve the intended orientation of logos, media and technical diagrams.
4. Share the initial locale and data versions between server and browser. Include relevant locale inputs in caches and invalidate formatted outputs when the user changes preferences.
5. Test a long translation, an RTL locale with mixed identifiers, different plural categories and dates near day boundaries. Check keyboard order, copying, missing-key behavior and accessible names with a fluent reviewer where available.

[Worked example and verification](references/guide.md)
