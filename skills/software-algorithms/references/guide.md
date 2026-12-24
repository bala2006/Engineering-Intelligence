# Merge ordered sensor streams

Each device emits nondecreasing timestamps. Return records globally ordered by timestamp, then device ID and source sequence. A full sort of N records costs O(N log N) comparisons and stores everything. Repeatedly scanning D device heads uses O(D) state but O(ND) comparisons.

Maintain the next item of each nonempty stream in a min-heap keyed by the declared ordering. Every remaining item follows its own head, so the minimum head is globally eligible. Emit it and replenish only that device. With initialization, total work is O(D + N log(D+1)) and state O(D). Include buffering inside the stream library when measuring real memory.

An idle live device breaks the assumption that every head is available. Choose a documented watermark and late-data policy or accept blocking. Never silently emit an apparently complete order using a timeout.

Compare against concatenation plus reference sort for duplicate timestamps, empty devices, one long stream and opaque payloads that cannot be compared. Inject a descending timestamp to verify the promised error policy. Benchmark two devices separately from thousands to reveal when a linear scan wins on constants.
