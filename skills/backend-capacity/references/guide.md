# Protect a report service

A pool holds 20 database connections for an average of 200 milliseconds each. With one connection per job the optimistic ceiling is about 100 jobs per second. An arrival rate of 150 for ten seconds can add roughly 500 outstanding jobs even before accounting for variability.

Check traces for time holding a connection during CSV encoding. If only 40 milliseconds require the database, materializing a bounded page and releasing early may help. Measure the memory and snapshot-consistency costs. An asynchronous job queue improves admission semantics but cannot sustain demand above service capacity indefinitely.

Interactive requests have short deadlines. Reject work whose predicted wait already exceeds its budget. Batch exports can queue if they have durable identity and visible progress. Separate quotas prevent a large tenant from consuming all slots.

Run a burst with a slow database and cancel a subset of clients. Compare completed useful jobs, expired operations still executing, tail wait and pool recovery against baseline. If the queue never drains after traffic drops, inspect leaked leases and hidden retries before increasing capacity.
