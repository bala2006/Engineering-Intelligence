# The test that expires only on Mondays

A reminder test intermittently finds zero overdue items. Rerunning it alone usually passes. Before increasing timeouts, capture the exact previous tests, configured time zone, process clock, database clock and worker identity. Compare a failed suite run to a passing isolated invocation.

Replay the same prefix and target in one process. If the failure returns, remove unrelated predecessors in chunks while retaining their relative order. Suppose a billing test freezes a global clock at the start of the week. Its cleanup runs only after the last assertion. A skipped branch leaves the override active for later tests.

Move clock ownership to the fixture. Install cleanup before the first operation that can fail and verify restoration after assertion failures and skips. Prefer injecting a clock into the component if other workers share the global clock concurrently. If the database supplies current time independently, either provide an explicit reference timestamp or test against a controlled database boundary.

Reproduce the original order, the reduced pair, reversed order and a shuffled parallel suite. Count outcomes for each environment. Ten passing reruns offer weak evidence against a rare failure. The stronger evidence is a deterministic reproducer that fails before the cleanup change, passes afterward and directly checks restored state. Retain that assertion and disclose remaining unstabilized dependencies.
