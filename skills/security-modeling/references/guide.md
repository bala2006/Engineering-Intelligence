# A customer export expires

A support export contains user-selected records. The approved design requires tenant-scoped generation, time-limited availability and purge evidence. Map the source, temporary workspace, object store, notification, access decision, audit trail and backup lifecycle. Include incomplete jobs and retry artifacts.

Compare streaming directly to the requester with generating an asynchronous file. Streaming reduces retained copies but may fail for large jobs or intermittent clients. An asynchronous export needs durable ownership, expiry and cleanup after cancellation. Choose based on actual size and recovery needs.

Set acceptance checks for a synthetic tenant. Confirm generated rows match the approved selection, notifications contain no exported data, access policy ends at the designated time and cleanup eventually removes the object and temporary copies. Simulate a stopped cleanup worker and verify the operational alarm and recovery.

If backup retention exceeds the advertised deletion interval, surface that mismatch to the data owner. Either revise storage placement or obtain an accurate approved retention statement. Do not equate user-facing expiration with physical erasure.
