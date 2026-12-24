# Introduce resumable imports

A single batch import times out. The product requires stable progress after a restart, no duplicate rows and cancellation without corrupting existing imports. Separate parsing, chunk identity, storage, checkpoint and progress display. The main uncertainty is whether the store can commit rows and a checkpoint together.

Start with a two-chunk fixture and a durable import ID. Interrupt immediately before and after the first commit. If row writes and checkpoint share a transaction, advance them together. If a remote service receives rows, require a stable operation key and reconciliation before promising exactly one effect.

Next add restart using the same source revision and parser configuration. Reject an incompatible revision instead of resuming at an offset in different data. Add cancellation at chunk boundaries, then expose progress derived from committed counts. Smaller chunks trade overhead for cancellation latency. Measure both with an intentionally slow consumer.

For rollout, route new imports through a flag. Let already started imports finish under their original format. Rollback stops new assignments while retaining readable checkpoints. Close only after proving completed contents equal a one-shot import, including an empty final chunk and a duplicate source row.
