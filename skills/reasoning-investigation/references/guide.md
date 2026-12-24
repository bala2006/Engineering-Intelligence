# Does cancellation stop the write?

An SDK promises a cancellable request. A product owner expects that closing the editor will leave the server unchanged. Read the client cancellation contract, queue implementation and service commit behavior separately. A stopped callback says little about server state.

Use a local fake service with gates for request arrival, commit and response. With no cancellation, verify all gates are reached and the stored revision changes. Repeat cancellation before dispatch, after arrival and after commit but before the response. Observe both the client completion event and a fresh read of durable state.

If the last schedule commits despite cancellation, change the product contract or add an explicit server-side workflow with a pending state. A compensating edit is appropriate only when it cannot overwrite someone else's intervening revision. If all schedules happened to cancel locally, retain the provider guarantee as the upper bound on what can be promised.

Record the SDK version, exact boundary, fixture and observed matrix. Make the most surprising case an integration check before upgrades. A fake proves application logic under a schedule. Repeat against an approved test environment before claiming vendor behavior.
