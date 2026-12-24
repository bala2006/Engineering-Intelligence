# A Java search client replies during registration

A legacy client returns a subscription handle. A cache hit can invoke the listener synchronously, while a network reply arrives on a worker. The caller only wants the first completed result.

## Define ownership before adapting

Track the terminal outcome and the optional handle under one synchronization mechanism. If completion arrives first, record the outcome and arrange for cleanup when registration returns. If the handle arrives first, detach it upon the first terminal event. Extract work while synchronized and perform arbitrary client callbacks outside the critical section. A handle closing itself may invoke another callback.

Copy the returned list into an immutable snapshot and interpret null according to the documented library contract. If no contract exists, surface a boundary error until a fixture or vendor documentation resolves it. Deliver UI state on the screen's designated dispatcher.

## Force difficult schedules

Use a fake client that can return immediately, invoke before returning, reply twice, fail registration or reply after cancellation. Count terminal deliveries and handle closures. Expect at most one terminal delivery, exactly one closure for each acquired handle and no UI updates to a cancelled screen.

A streaming interface would preserve fresh results after the cache hit. Choose it only when callers can represent multiple revisions and close the subscription.

## Protect compatibility

If the Java-facing signature must stay stable, keep the existing callback overload and adapt it behind a Kotlin-specific entry point. If the client is fully internal and all callers can migrate together, replacing the signature can remove adapter maintenance. Compile representative Java and Kotlin calls in either case.

[Kotlin and Java interoperability](https://kotlinlang.org/docs/java-interop.html)
