# An editor rotates during a save

An order editor has a selected tab, an order ID, editable lines and a pending submit operation. Users expect to recover their draft tomorrow, while the product only promises to restore the tab after interruptions.

Store the order ID and tab as compact reconstruction data. Save the actual draft under the account and order ID. Atomically persist the submit operation with the exact draft revision it represents. Saving on every keystroke may cost too much. If writes are debounced, show when edits reach disk and define what can be lost before the next checkpoint.

## Exercise each boundary

- Rotate twice with submit awaiting confirmation. Count request identities and receipts. The visible pending operation must retain one identity even if transport retries occur.
- Move the task to the background. In a disposable test environment, recreate it after system process termination. Verify a changed process ID, the same committed revision and a single pending indicator. Recreating the activity alone cannot prove this.
- Reopen after a deliberate dismissal. Accept the default tab and require the saved draft.
- Switch accounts before the old response arrives. Confirm that no order data crosses accounts.

If the server cannot deduplicate an uncertain submission, reconcile its receipt before allowing another attempt.

## Diagnose by lifetime

| Survives | Fails | Investigate |
| --- | --- | --- |
| Ordinary redraw | Rotation | Screen owner and recreation keys |
| Rotation | Process recreation | Data held only in memory |
| Process recreation | Deliberate dismissal | Whether durable storage was ever written |
| Fresh launch | Account switch | Key scoping and account isolation |

[Android state preservation](https://developer.android.com/topic/libraries/architecture/saving-states) · [UI event handling](https://developer.android.com/topic/architecture/ui-layer/events)
