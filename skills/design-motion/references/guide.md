# A draggable bottom sheet receives a second command

A user opens a details sheet and drags it closed before the opening animation finishes. A delayed completion previously moved focus into a hidden sheet.

## Compare control models

A queue of open and close animations preserves every instruction but can keep moving after the user has changed direction. For an interactive sheet, accept the newest target immediately. Sample the current position and, if supported, velocity. Invalidate the old transition identity before starting the next one. Keep drag progress tied to the pointer while the gesture owns the sheet.

When reduced motion is requested, switch directly to the settled state with a clear heading and focus update. Use the same semantic commit operation for animated and immediate paths.

## Inspect a failure trace

Log input time, transition identity, target, current progress and focus target. Interrupt at 10%, 50% and 90% progress and release with different velocities. If the visual state is correct but focus jumps later, reject stale completion events. If the sheet itself jumps, inspect whether reversal restarted from an endpoint.

Require a single settled state per final command, correct background interaction and frame timing within the product's device budget.

## Separate timing from performance

An excessively long but consistently smooth transition needs a duration or interaction change. A short transition whose first movement is delayed needs an input-to-paint trace. Measure time from input to first visible change independently of time to the final resting position.

[W3C animation from interactions](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)
