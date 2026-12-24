# Close a bounded worker queue

A queue offers submit, take and close. Define close as preventing new submissions while allowing accepted jobs to drain. A producer blocked on a full queue and a consumer waiting on an empty queue both need to observe closure in their respective schedules.

Use one protected state containing the queue and closed flag. Producers wait while full and open, then reject if closed. Consumers wait while empty and open, then return a terminal result only when empty and closed. Recheck predicates after every wake. Closing changes both predicates and must wake both kinds of waiter.

Remove the job under protection and execute outside the lock. If cancellation after dequeue should return the job, define ownership transfer and retry identity. Otherwise document that acceptance and completion are distinct guarantees. A lock-free replacement adds complexity for safe reclamation and blocking shutdown.

Set capacity to one. Pause a producer on a full queue, close, drain and check that only the accepted job executes. Repeat with multiple sleeping consumers and with a callback that submits recursively. If any test stalls, capture the wait graph before allowing a watchdog to end it.
