# A reservation form reports availability too early

A user chooses a room and dates. The availability check for Tuesday arrives after a newer Wednesday request. Meanwhile another customer can reserve Wednesday before submission.

## Choose the right feedback

A synchronous format check can catch reversed dates locally. Availability belongs to a remote check keyed by room, dates, guest count and request generation. Cancel superseded checks where possible and ignore mismatched results. Phrase availability as provisional until the reservation service confirms it.

On a conflict, return the user to the relevant date control with the room and guest count preserved. If several fields failed, use an error summary that links to each affected control. A transient banner alone can disappear before the user learns how to recover.

## Force failures in order

Delay Tuesday, confirm Wednesday, then deliver Tuesday's rejection. Verify Wednesday remains selected. Reject the final submission with a genuine Wednesday conflict and confirm the correction is announced exactly once. Finally drop a successful confirmation reply. Require a status lookup or explicit review before a second reservation attempt.

Count committed reservations and compare the confirmation identity with the selected room and dates.

[W3C form feedback](https://www.w3.org/WAI/tutorials/forms/notifications/)
