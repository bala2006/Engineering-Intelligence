# Which requests count as successful?

Consider a document service with a hypothetical objective of 99.9% of eligible reads returning the correct version within 800 milliseconds over thirty days. A fast stale response fails the objective. Counting only HTTP status codes would hide that failure. Record the requested and served version relationship as a bounded category. Keep the actual document identifier out of aggregate labels.

In a representative interval of 100,000 eligible reads, 1,200 exceed the latency bound, 500 return stale content and 200 exhibit both failures. The union is 1,500 bad reads. The observed error fraction is 0.015. Divide by the permitted 0.001 fraction to obtain a burn rate of 15. Extrapolating time to budget exhaustion requires assumptions about future traffic and existing expenditure. Retain raw event counts so daily totals can be weighted correctly. [Google SRE Workbook on alert design](https://sre.google/workbook/alerting-on-slos/)

Compare a long detection window with a short confirmation window. The former reduces transient noise, while the latter allows a resolved incident to stop paging quickly. A small tenant with two requests can yield an alarming fraction after one timeout. Use volume-aware thresholds, a separate availability probe or a ticket for sparse traffic. Preserve visibility into that tenant even when the global total is healthy.

**Verification exercise** — inject one synthetic stale version into a test stream and confirm a single bad event. Stop the stream and check for a missing-data warning. Compare edge totals with instrumentation totals to find dropped records. Bound label combinations and confirm sensitive identifiers are absent from the exported series.
