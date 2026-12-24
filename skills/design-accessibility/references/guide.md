# A modal deletes the item that opened it

A project list opens a destructive confirmation dialog from an action attached to each row. Cancel can restore focus to the trigger. Success removes that trigger entirely.

## Specify the transitions

- On open, expose an accessible dialog name and a concise consequence. For this irreversible operation, start focus on the least destructive action. Keep background controls unavailable while the modal is active.
- On Tab and reverse Tab, cycle through available controls. Confirm there is always an operable way out. On Escape before submission, cancel and restore focus to the original control.
- On submission, expose progress and prevent repeated activation. If cancellation becomes impossible, communicate that state and provide a recovery path for timeout.
- On failure, preserve context, announce the error once and expose retry. On success, move focus to the next logical row or the empty-state action.

## Verify beyond an automated scan

Run the sequence with the first, middle and final remaining row. Inspect the active element after each transition. Listen for the project name, the consequence and the final result with an actual screen reader. Record any combinations checked only by inspecting markup as pending manual verification.

## Choose the platform mechanism

A native modal may already provide focus containment and background isolation in the supported browser set. Verify those behaviors before adding custom key handlers. If a design system supplies the modal wrapper, test the composed result. Two independent focus traps can produce a loop that skips the cancel action.

[WAI modal dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/)
