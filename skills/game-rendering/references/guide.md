# A bridge disappears only on the first approach

The camera can see a bridge through the valley. The scene appears complete after a second approach. Average frame rate and successful presents are similar on both runs.

## Split by the earliest missing evidence

| Observation | Next check | Repair candidate |
| --- | --- | --- |
| No extracted instance | Stream readiness and entity activation time | Schedule residency earlier |
| Extracted but culled | World bounds and camera history | Recompute transformed bounds |
| Visible but absent from submission | Batching reason and pipeline readiness | Prepare required pipeline variants before use |
| Submitted with zero visible samples | Clip coordinates and depth history | Correct the failing state or test |
| Correct color before compositing | Pass dependencies and target lifetime | Restore the missing read or resolve |

An always-visible override can locate an erroneous cull. Leaving it enabled raises work across every view and obscures the original error.

Record expected bridge instance IDs and a small set of stable reference pixels for several fixed viewpoints. A batching change may legitimately alter draw counts. Compare object contribution, missing-instance reasons and final image regions instead. Repeat with cold cache, warm cache and constrained streaming bandwidth. Report display cadence separately from visual completeness.

[Unreal Engine render dependency graph](https://dev.epicgames.com/documentation/en-us/unreal-engine/render-dependency-graph-in-unreal-engine)
