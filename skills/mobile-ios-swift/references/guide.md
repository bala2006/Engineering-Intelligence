# Two scenes edit one itinerary

A shared repository caches itinerary 7 at revision 18. Windows A and B display it simultaneously. A changes the departure time while B renames a stop. B commits revision 19 before A's save completes.

## Choose where to merge

Keep separate editable snapshots and base revisions for each scene. Give each write a precondition on its base version if the service supports it. On conflict, offer a merge for independent fields only when the combination remains valid. A renamed stop and a changed departure may appear independent while a changed route can invalidate the departure entirely.

A main-actor model can still observe a newer revision after an awaited call. Capture the operation identity, document identity and local edit generation before submission. After resuming, check all three before marking a scene clean. A late receipt may update the shared repository without clearing newer unsaved text in the editor.

## Prove the recovery path

Delay A's receipt. Switch A to another document and return. Relaunch with a pending draft. Require an intact revision 19 in the repository, an explicit conflict or valid merged revision, and no stale success banner on the second document.

## Reject an incomplete repair

Cancelling a view-owned task can stop local delivery while an already accepted remote write remains durable. Reconnect with both scenes closed and inspect the stored revision. If the service committed the operation, reconcile that receipt when the document reopens. Starting another save from the old draft can overwrite a successful change.

[SwiftUI model ownership](https://developer.apple.com/documentation/swiftui/managing-model-data-in-your-app) · [Swift MainActor](https://developer.apple.com/documentation/swift/mainactor)
