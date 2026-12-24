# Edit a shared draft without losing changes

Two editors fetch revision 8 and submit different titles. A last-write-wins policy is simple and acceptable for some preferences. For shared drafts, require the representation's strong validator on replacement. The client sends If-Match with the tag from the original read. Compare and update atomically at storage.

After editor A succeeds, editor B's stale precondition normally yields 412. Preserve B's unsent input. Show the current document and offer a merge. Silently fetching the new tag and repeating the old replacement defeats the protection. If tags change for unrelated representation differences, choose a consistent representation or design an explicit revision field.

Disconnect A after commit but before the response. A retry using the old validator may fail. Read current state and reconcile against the requested edits. If authorship matters, compare a recorded operation ID instead of inferring success from equal content.

Check one successful write per starting revision, status and response headers, retained unsaved input, missing-precondition policy and response through a caching intermediary. Document whether independent field edits can merge automatically.
