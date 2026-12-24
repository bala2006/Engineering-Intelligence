# An invoice changes its due date after travel

An invoice is due on April 7 in the issuer's local calendar. The client treats the date as midnight UTC and formats it in a western time zone. The invoice appears due on April 6.

## Resolve semantics before selecting a formatter

If the business rule specifies a civil date, preserve its year, month and day across display zones. If payment closes at a particular instant, store that instant and explicitly communicate the relevant deadline zone. A recurring local deadline may require a named zone and a policy for ambiguous or nonexistent local times. Verify the service contract before changing storage.

For a right-to-left invoice, set the document direction and isolate invoice identifiers whose Latin letters, punctuation and digits may reorder visually. Keep the complete sentence translatable so the amount and date can appear in natural order. Select currency from the invoice and formatting conventions from the viewer's locale.

## Test with observable invariants

Switch locale while keeping the same invoice loaded. Compare the copied identifier, numeric amount, currency and due date against the canonical record. Check mixed punctuation, long labels, screen reader order and reload with cached data. Flag untranslated fallback text for review.

## Compare fallback policies

For ordinary helper text, a documented fallback language can preserve task completion. For consequential terms where an approved translation is required, use the product's explicit unavailable state and route the missing key to review. A silently blank label makes both policies impossible to verify.

[JavaScript internationalization APIs](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl) · [W3C structural directionality](https://www.w3.org/International/questions/qa-html-dir) · [W3C inline bidirectional markup](https://www.w3.org/International/articles/inline-bidi-markup/)
