# The slowest bar is not the bottleneck

A thumbnail request starts a 90 ms remote read and 70 ms metadata lookup together. Decoding costs 30 ms after both finish. The nominal critical path is 120 ms. Removing the entire metadata lookup cannot shorten that ideal path. Adding all three durations overstates wall time.

Inspect overlap on the actual timeline. A shared pool might serialize the two requests only under load. Test one caller and a representative burst. Compare queue wait, active service time and request completion. If the remote read dominates, simulate a local response with the same bytes to estimate the possible gain before building a cache.

Keep cache state, network conditions and image distribution comparable. Alternate run order and report cold loads separately. Include cancellations and errors in outcome accounting. Do not calculate a fast percentile by dropping timed-out requests without reporting their count.

A faster decoder might allocate large scratch buffers that reduce concurrency. Verify peak memory and tail latency at the intended load. Revert the optimization if it shifts the bottleneck into a tighter resource budget.
