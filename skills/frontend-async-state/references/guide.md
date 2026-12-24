# An older failure rolls back a newer edit

A project starts with title Draft and a gray label. The user renames it to Final and then changes the label to amber. The label update succeeds first. The title update fails. A rollback that restores the original object erases the successful label change.

## Represent intent explicitly

Record each edit as a separate operation with an ID, affected fields and base revision. Render the last confirmed state plus pending changes in order. On rejection, remove only the rejected operation and derive the view again. If the service returns whole records from different revisions, compare documented versions before adopting them. Where responses lack an ordering contract, serialize overlapping edits or revalidate after settling.

Operation-level rollback costs more bookkeeping than disabling the control during submission. For infrequent consequential changes, waiting for confirmation may be preferable. For fast independent editing, preserve the user's ability to continue.

## Challenge all completion orders

Resolve title and label in both orders with success and rejection combinations. Repeat after navigating away and switching accounts. Require an amber label and original title for the example, no orphaned loading state and an error attached only to the failed field.

## Avoid an adjacent race

A stale request's cleanup block can clear the loading flag belonging to the latest request even when its result is correctly ignored. Complete the stale request while the current one remains blocked. The current pending state must survive until its own terminal outcome.

[React effect lifecycle](https://react.dev/reference/react/useEffect) · [AbortController](https://developer.mozilla.org/en-US/docs/Web/API/AbortController)
