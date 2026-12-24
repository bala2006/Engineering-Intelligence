# A test oracle for merged intervals

An optimized calendar combines overlapping half-open intervals with integer endpoints. Adjacent intervals must also merge. Empty intervals are ignored. Reversed endpoints are rejected. A test that compares only total occupied duration cannot detect a shifted booking.

Use a tiny domain such as endpoints from minus four through four. For each valid input, expand every interval into a set of occupied integer slots. Construct the expected output by scanning the ordered slots into maximal contiguous runs. This oracle avoids repeating the implementation's sorting and merging decisions.

Compare canonical outputs directly. Also assert that input permutation leaves the output unchanged, that normalizing twice changes nothing and that splitting one valid interval at an interior point preserves the result. Translation by a constant should translate the output equally when the shifted endpoints remain representable. Test invalid inputs separately so shrinking cannot turn a rejection into an unrelated value mismatch.

Suppose the implementation keeps two intervals when one ends exactly where the next begins. Shrink to two nonempty adjacent intervals with one slot each. The slot set still matches, but the canonical output differs. Save that case and verify the invariant that consecutive results have a strictly positive gap.

For large inputs, keep the cheap relations and sample small windows against the exhaustive oracle. Record coverage of equal endpoints, nesting, duplicates and zero-length intervals.
