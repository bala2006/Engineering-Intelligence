# The thumbnail that belongs to yesterday's row

A scrolling list reuses cells. A slow image request for item A finishes after the cell has been rebound to B and then to A again. The first A request fetched an older revision. Comparing only item identifiers accepts the obsolete result. Every callback can run on the main thread and the defect still occurs.

Replace the fetch operation with manually completed requests. Bind A, then B, then the updated A. Complete B while the final request is outstanding. Observe both the visible image and the loading state. Complete the newest A and finally the oldest A. The newest image must remain visible. Repeat with the oldest callback failing and with duplicate delivery.

Compare canceling previous work against checking a generation when publishing. Cancellation saves resources when honored, but an already queued callback may still run. Issue a distinct token per binding and invalidate it on reuse or disposal. Perform the ownership check and state update together on the UI owner. Consume a terminal token before invoking code that may bind another item synchronously.

Verify that stale completions cannot clear the current error, spinner or accessibility description. Add a forced reentrant bind from the observer and a disposal before completion. Keep resource cleanup independent of whether the obsolete result is displayed. Repeat under actual scrolling to catch scheduling costs outside the deterministic test.
