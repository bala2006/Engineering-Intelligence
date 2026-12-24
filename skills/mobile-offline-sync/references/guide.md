# A field technician closes a work order offline

A work order starts at revision 4. The technician records a completion note and closes the order underground. Dispatch reassigns it before the phone reconnects.

## Record intent precisely

Store the draft note and closure request with the work order ID, account, operation ID and revision 4. Show a pending closure locally. Keep attachments as explicit dependencies if the service requires them before closure. A crash between recording the note and queuing the closure must leave either both changes durable or neither.

On reconnect the service sees revision 5 and rejects the closure. Preserve the note for review. Refresh assignment and explain whether the original technician can still submit. Blindly choosing the most recent device timestamp risks closing someone else's assignment.

## Rehearse ambiguous outcomes

In a second fixture, allow closure and drop the acknowledgment. Restart the worker. Query operation status or retry under the same supported deduplication key. Verify one closure event in service history and an empty queue after reconciliation.

If the service provides neither identity nor a reliable status query, keep the request pending for explicit review. Document that limitation when reporting offline support.

## Avoid a hidden duplicate

If an operation succeeds remotely but reconciliation crashes before the queue entry is removed, the next worker sees a plausible pending operation. Commit receipt storage, local state reconciliation and queue removal together. Rehearse process loss between each pair of those actions using the same original operation identity.

[Android offline-first data layer](https://developer.android.com/topic/architecture/data-layer/offline-first)
