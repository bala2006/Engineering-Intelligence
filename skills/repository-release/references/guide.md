# A release that changes persisted timestamps

An exporter starts recording milliseconds where older readers expect seconds. Unit tests pass because the new writer and reader were upgraded together. Rolling back the executable after new writes would leave older readers displaying incorrect dates.

Build the compatibility matrix before deciding whether the rollout is reversible. Test an old reader with old data, a new reader with old data, both readers with new data and a downgrade after a partial write. Include zero, boundary values and recovery from interrupted migrations. Use explicit field names or a version discriminator when the numeric ranges overlap.

If deployments can be ordered, first ship a reader capable of handling both encodings and keep writing seconds. Confirm that every supported reader has adopted that version before switching writers. If offline consumers can return later, preserve a backward-compatible representation for the promised window or publish a clearly versioned incompatible format.

Rehearse a stop condition using a synthetic canary. Suppose the tolerance is zero timestamp conversion errors. Inject one malformed sample and verify that telemetry separates malformed records from application crashes and that the rollout halts. Determine which writer can safely resume after rollback.

Record the consumer matrix, migration checkpoint, artifact identities and tested recovery command in release evidence. Keep the old reader available until support and data retention obligations permit removal.
