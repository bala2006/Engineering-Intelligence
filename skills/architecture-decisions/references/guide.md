# Split invoicing from orders?

Suppose invoicing needs independent formatting changes and occasionally saturates CPU, while order acceptance and invoice numbering must agree. Trace the transaction that allocates a number. Moving that invariant across services adds coordination even when formatting is the only part causing pressure.

Compare three candidates. In-process formatting is simplest when bounded work stays below the request deadline. A separate worker with durable job records isolates CPU without moving numbering. An independently owned invoice service becomes attractive if teams require a different data lifecycle and can define a stable asynchronous contract. Include deployment and recovery labor in the comparison.

Prototype a local transaction containing order, number and pending job. Kill the worker between storing a PDF and recording completion. Use an immutable job revision and a deterministic destination so retries reconcile the same artifact. Block publication of superseded revisions.

Measure accepted orders per second, queue age at peak, duplicate publications and time to drain after restart. If a backlog blocks order writes through shared storage pressure, isolate that resource or reconsider the service boundary. Keep the state machine readable by the previous worker during rollback.
