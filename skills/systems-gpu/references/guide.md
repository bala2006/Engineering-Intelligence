# Fuse normalization and thresholding

A pipeline reads a float array, writes normalized floats, rereads them and writes one byte per classification. Ignoring caches and parameters, the two kernels move roughly 13 bytes per element. A fused pass could approach five. This estimates traffic, not elapsed speedup.

First verify that no downstream stage needs the intermediate normalized values. Use a fused kernel when normalization parameters are already available. If parameters require a global reduction, keep that dependency explicit. A single dispatch with an invalid cross-group assumption can produce unstable results.

Measure launch gaps and actual bandwidth. With small batches a CPU loop may finish before the first transfer completes. With resident device data compare kernel times, achieved bandwidth and spills. Stream overlap only helps independent buffers with valid lifetimes until completion.

Compare outputs around the threshold, outliers, non-finite values and nonmultiples of the tile width. Arithmetic reassociation can flip a category near the cutoff. Keep an explicit policy for precision and ties. If the fused kernel shortens compute but delays another critical operation, use full-pipeline latency to decide.
