# A gallery that grows on every visit

A gallery process grows after repeatedly opening and closing the same set of images. Compare two controlled loops. The first reuses a fixed set of image keys. The second rotates through fresh keys of the same dimensions. Keep display size, prefetch depth and decoder concurrency fixed.

Measure after initial warm-up, after each batch and after pending decode jobs finish. Record live thumbnail counts, decoded pixel bytes, cache charges, in-flight buffers and resident process memory. A plateau under repeated keys with growth only under fresh keys points toward unbounded cache admission. Growth in both loops warrants inspecting who retains closed screens, callbacks or work queues.

Suppose retained screen counts return to baseline while resident memory remains high. Check whether allocator capacity is reused on the next identical loop. Stable live memory and stable subsequent peaks support reuse. A rising native handle count points toward omitted cleanup even if managed objects disappear.

Compare a byte-bounded cache with reduced decoder concurrency. The former controls persistent retention across many image dimensions. The latter limits transient duplication at the cost of load latency. Test cancellation during decode, rapid navigation and return to a recent image. Report retained bytes per visit, peak memory, cache hit rate and time to first readable image. Document any device memory that the measurement tooling cannot attribute.
