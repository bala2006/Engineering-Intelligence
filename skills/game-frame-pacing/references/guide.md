# A benchmark averages sixty frames per second and still hitches

On a 60 Hz fixed-refresh display, a nominal refresh interval is about 16.67 milliseconds. A frame displayed for two intervals produces a visible hold of about 33.33 milliseconds even if the application submitted additional work earlier.

## Capture the actual interval

Choose representative startup, traversal and combat sequences. Record the first visible frame, end of interactive loading, pipeline creation events and displayed timestamps where supported. Count unique displayed frames separately from repeated scans. Predeclare a small timestamp tolerance consistent with the measurement tool. Avoid computing instantaneous FPS for each frame and averaging those reciprocals.

If only first traversal hitches, compare pipeline cache and streaming events against the delay. Prebuilding every variant can move latency to startup and increase memory. Prioritize required variants and measure the cost of remaining misses. If warm runs also stall, compare GPU duration against queue idle periods before lowering shader complexity.

## Acceptance evidence

Include run length, tail durations, longest displayed hold, missed refresh count and startup delta. Compare fixed reference viewpoints and expected object IDs. For a zero-miss target, report any observed miss and the exact tested duration. A clean sample cannot prove all future runs.

## Read a timeline

| Observed interval | Next measurement |
| --- | --- |
| GPU idle before a long submission gap | CPU work, task waits and pipeline compilation |
| GPU continuously busy and late | Pass durations and memory pressure |
| Rendering complete well before a late display | Queue depth, compositor and refresh timing |
| Smooth display timestamps with a jumping camera | Simulation tick spacing and snapshot interpolation |

[Android frame pacing](https://developer.android.com/games/sdk/frame-pacing) · [Unity Profiler](https://docs.unity3d.com/Manual/Profiler.html)
