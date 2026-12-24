# Correct yesterday's totals without duplicating today's data

An analytics table stores one daily total for each store and currency. Order events have a stable event ID, order ID, event time, ingestion time and signed amount in minor units. A refund is a distinct event. Deduplicating on order ID alone would silently drop legitimate refunds. Preserve the event ID and separate currency totals throughout the pipeline.

Consider a frozen slice of 1,000 deliveries containing ten repeated event IDs, two malformed rows and five valid events outside the selected reporting day. Assume these categories are disjoint. Expect 983 accepted events for the day, two quarantined rows and five routed to other partitions. Confirm the sum of accepted amounts against a separate source query. Equal row counts alone can conceal offsetting errors.

A stream processor estimates event-time progress through a watermark. Use observed delay distributions and the business correction deadline to choose how long updates remain open. Events arriving later need an explicit correction or reconciliation path. Keep provisional output distinguishable from settled totals. [Apache Beam programming guide](https://beam.apache.org/documentation/programming-guide/)

Stage a replacement partition using a fixed source boundary. Coordinate with the live writer so newer events are either included in a subsequent replay or merged under an atomic publication protocol. If publication succeeds and the checkpoint fails, recognize the published revision on retry. Reappending the same total would double it.

**Acceptance exercise** — replay the slice in a different order, deliver one late refund, then repeat the backfill. Verify the affected store changes once, other currencies are stable, quarantined records remain traceable and readers observe complete revisions.

## Boundary case

Suppose job A publishes revision 41, loses its checkpoint and job B advances the partition to 42. Inspect a durable publication ledger committed atomically with the revision. A matching A identity and digest allows repairing A's checkpoint without changing the current pointer. A conflicting digest means stop and investigate nondeterminism. If A is absent, retry only against the expected base revision or recompute against the newer snapshot. A lookup of the latest pointer alone cannot distinguish superseded success from absence. Test both lost acknowledgment and stale-writer races. Keep ledger history at least through the supported replay horizon.
