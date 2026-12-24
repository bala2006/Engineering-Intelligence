---
name: software-contracts
description: "Use when designing functions, public interfaces, nullability, generics, error handling or cross-language contracts."
metadata:
  domain: "software"
  triggers: "programming languages|type system|generics|nullability|public interface|language design|error handling|type safety|exceptions|function signature"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Design types and error boundaries across languages

1. Read real callers before changing a signature. Record value ranges, ownership, mutation, lifetime, units and the distinction between missing, empty, unknown and invalid. Identify where external representations enter typed code.
2. Represent mutually exclusive outcomes with a tagged alternative when callers need different recovery. Use a plain return for total operations. Choose exceptions or explicit errors consistently with the host's propagation and cleanup model.
3. Compare compile-time prevention with runtime validation. Decode untrusted or evolving data once at a boundary. Keep internal types narrow, but preserve unknown external fields when a round trip requires them.
4. Exercise old callers and data in both directions. Verify resource cleanup after partial construction, rejected input and cancellation. Reconsider the API when routine callers must inspect error strings or duplicate conversions.

[Worked decision and verification](references/guide.md)
