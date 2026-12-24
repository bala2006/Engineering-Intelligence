# Search results leap back to a previous query

Type an initial query A, immediately issue B and let B finish first. Keep the route mounted throughout. A final mounted check succeeds for both replies and still permits A to replace B.

## Build an ordering fixture

Use a fake repository whose requests complete under test control. Assign each request a generation scoped to the search owner. Only the current generation can update results, loading state or errors. If the repository supports cancellation, cancel superseded work as a resource optimization. Still test a completion that was already in flight.

Run the sequence with A succeeding, failing and returning an empty page after B. Confirm that query B retains its rows, selection, loading indicator and error state. Pop the route before either result in a separate test. Verify listener counts return to baseline.

## Check the frame cost independently

Record a profile trace while typing and scrolling a long result list. If sorting runs on every rebuild, cache by query and data revision. Include locale when it controls ordering. Compare tail frame times and retained snapshots after repeated searches. A generation counter fixes ordering without making expensive rendering cheaper.

## Distinguish cleanup from freshness

| Evidence | Correction |
| --- | --- |
| Old query replaces new while still mounted | Gate delivery by generation |
| Same event delivered twice after reopening | Check listener ownership and detachment |
| Correct rows with stale thumbnails | Check row identity and image cache keys |
| Correct content with late frames | Profile the UI and raster phases independently |

[Flutter performance profiling](https://docs.flutter.dev/perf/ui-performance)
