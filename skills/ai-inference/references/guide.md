# Batch a document classifier

A classifier handles short messages and long reports. One long example pads the whole batch. Inspect the length histogram and compare useful tokens with padded tokens. At lengths 64, 64, 64 and 1024 the useful fraction of a dense padded batch is 1216 divided by 4096. Runtime cost may scale differently.

Compare fixed-size batching with length buckets and a maximum wait per request. Bucket isolation reduces padding but rare sizes can wait too long. Use a deadline or a token budget and cap total active memory. Keep a map from input identity to output so reordering does not mix results.

Evaluate lower precision separately with representative calibration where required. Track per-class recall, confidence shifts near action thresholds and rare-language failures alongside latency. An unchanged overall accuracy can hide regressions on a small group.

Measure at several arrival rates, including a burst of long documents. Check cold load time, timeouts, queue age, completed documents per second and device memory. If an operator silently falls back to the host, inspect transfer costs and supported shapes before claiming acceleration.
