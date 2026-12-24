# Attach a receipt with limited access

A travel app only needs one receipt image for a claim. Compare a system selection flow with library-wide access. A picker preserves the user's choice and may avoid a broad permission. Confirm availability and the lifetime of the returned access on each supported platform before choosing a background upload design.

## Preserve intent through interruptions

Associate the picker request with the current account and claim ID. Disable duplicate launches. When the response arrives, verify the initiating claim is still editable. Treat cancellation as an ordinary return to the draft. If access has expired, request a fresh selection and explain that the pending attachment needs attention.

For delayed upload, verify whether durable access is possible. If policy permits, an application-owned temporary copy can decouple upload from grant lifetime. Account for disk quotas, retention, deletion after cancellation and the privacy cost of a second copy.

## Test for loss and overreach

Start two claims and return the first selection after switching to the second. Assert zero attachments on the second claim. Revoke access before the worker starts. Confirm no empty uploads, no repeated prompts and preserved typed text. Retry with a fresh selection and require exactly one attached receipt.

[Android runtime permission workflow](https://developer.android.com/training/permissions/requesting)
