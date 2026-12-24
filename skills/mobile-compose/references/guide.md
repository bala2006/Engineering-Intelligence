# Expanded rows move after sorting

A ticket list sorts by priority. Each row has local expansion state, a thumbnail request and a click action. Expanding ticket 42 and raising ticket 17's priority sometimes transfers the expansion to the new occupant of the original slot.

## Isolate identity from throughput

Create six deterministic tickets. Expand 42, reorder, remove the first row, scroll beyond the viewport and return. Assert the expanded label and click target against ticket identity after every operation. Check uniqueness across sections before choosing a key. A section prefix resolves genuine duplicate presentations, but also determines whether a ticket keeps state when changing sections.

Use stable keys in the container. Hoist expansion if it must outlive the row. Key thumbnail work by the image identity and revision so replacing the image under the same ticket can invalidate it. Give a delayed first request a chance to finish after a second request.

## Measure with a real workload

Generate the production-sized list once. Compare identical scroll paths over repeated warm runs with the same refresh mode and image cache conditions. Report missed-frame count, high-percentile duration and memory change. A lower recomposition count alone cannot establish a smoother result.

## Check what would invalidate the optimization

A sort cached only by list identity can go stale when priority changes in place. Repeat a priority edit without replacing the collection, then repeat with a fresh collection containing equivalent values. If the two outcomes differ, fix the observable data contract before adjusting key selection or cache lifetime.

[Compose performance guidance](https://developer.android.com/develop/ui/compose/performance/bestpractices)
