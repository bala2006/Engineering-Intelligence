---
name: mobile-kotlin-java
description: "Specify JVM boundary contracts in mixed Android code. Use when Java callbacks, platform types, Kotlin coroutines or mixed-language callers disagree about ownership and failure."
metadata:
  domain: "mobile"
  triggers: "kotlin|java interop|java interoperability|kotlin coroutines|platform types|java callbacks|android java|java android|jvm interop|kotlin java|java|kotlin android"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Make the Java and Kotlin boundary explicit

1. Find both declarations, every public caller and the actual compiled library version. Read nullability annotations, thread requirements, callback multiplicity, error representation and cancellation behavior. Treat undocumented cases as uncertainties to reproduce.
2. Give incoming platform values explicit Kotlin types at the boundary. Distinguish an absent result from a failed operation. Check container elements and copy data that the producing side may mutate after the callback.
3. Match the adapter to the contract. Use a single terminal result for a one-shot operation and a subscription with explicit cleanup for an event stream. Handle callbacks that fire before registration returns. Serialize completion and cancellation with a single owner.
4. For a public change, compile a small client in each language. Check generated signatures, overload resolution, checked exceptions and binary consumers if the library ships independently.
5. Test null, duplicate callback, late success after cancellation and synchronous failure. Return to the smallest adapter boundary if the fix propagates null assertions or blocking waits throughout the UI.

[Worked example and verification](references/guide.md)
