# Count categories in a large event log

Updating one shared counter array from all workers creates contention on popular categories. Partition the input into contiguous chunks, accumulate per-worker counts and merge once. For 64 workers and 256 eight-byte counters the local arrays alone consume 128 KiB. A million categories changes the trade-off substantially.

Compare a dense private array with sparse per-worker maps and partitioning by key. Dense arrays favor compact domains. Sparse maps reduce initialization and merge cost when few keys appear. Key partitioning can overload a single worker if one category dominates. Align independently written blocks where the platform and measurements justify it.

Measure parse, count and merge separately. If 20 percent of runtime remains serial, the ideal eight-worker speedup is about 3.33 before overhead. Small additional gains may be limited by memory bandwidth or imbalance rather than lock cost.

Validate counts per category and total on a hot-key distribution, uniform inputs, empty chunks and values near accumulator limits. If parallel results vary, audit ownership and merge order. Compare actual elapsed time with the best single-thread traversal, including data preparation.
