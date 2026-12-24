# A stale fill after a price update

A reader misses and starts fetching product revision 11. A writer commits revision 12 and deletes the cache key. The first reader publishes revision 11 after deletion. A simple invalidate-on-write scheme allowed a full extra lifetime of stale data.

Compare short expiration with a revision fence. Expiration is cheap for approximate summaries with a clear age budget. For a price preview that must follow an acknowledged update, store the new generation durably and allow a fill only for the generation read. A separate generation lookup has its own latency and consistency requirements. Confirm the purchase against authoritative state.

Use barriers to reproduce both orderings. Repeat deletion with a negative cache entry, then create the same visible identifier. Scope entries by catalog and currency. Prevent one customer's negotiated price from entering a shared response.

Measure requests reaching origin under 100 simultaneous cold reads for one key and under many distinct keys. Coalescing helps only the former. If cache unavailability saturates origin, apply bounded admission or omit the optional preview with a clear unavailable state.
