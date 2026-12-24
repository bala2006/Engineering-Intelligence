# The total doubles after retry

A receipt displays twice the expected amount after a transient disconnect. Preserve request identity, persisted order IDs, event counts and rendered line IDs using synthetic data. Compare a single successful run to a retry with the same logical request.

Check the durable ledger first. Two orders indicate duplicated admission. One order and two projections implicate delivery or projection. A correct projection with doubled rendering points toward view reconciliation. A screenshot cannot distinguish the cases.

Schedule a disconnect after persistence but before acknowledgment. If the worker applies the same event twice, compare a transactional processed-event record with rebuilding the projection from canonical facts. The former reduces repeated work but needs retention aligned with replay. Rebuilding is simpler for small bounded projections. Avoid suppressing equal amounts since distinct purchases can share an amount.

Test three schedules with explicit barriers. Replay the same event after restart, deliver two distinct equal-value orders, and interrupt between recording identity and applying state. Require the expected balance and ledger count after every recovery. If the last case loses an update, the deduplication record and mutation need one atomic boundary.
