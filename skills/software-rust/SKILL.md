---
name: software-rust
description: "Design Rust ownership, error boundaries and trait contracts. Use when borrow checking, lifetimes, cloning or generic interfaces complicate a crate."
metadata:
  domain: "software"
  triggers: "rust|rustc|cargo test|rust crate|borrow checker|rust lifetimes|rust ownership|rust traits|rust borrow|rust async|trait bounds|borrowed value|rust generics|cargo build"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Derive the interface from who keeps the value

1. Confirm the crate edition, supported compiler, enabled features and public consumers. Reduce the first compiler diagnostic to the conflicting borrow, move or missing bound. Mark the owner, last actual use, mutation points and anything that retains the result.
2. Borrow when the caller keeps storage alive for the entire use. Transfer ownership when the recipient should outlive the caller. For independent readers, compare copying small values with sharing immutable storage. Lifetime annotations describe relationships and cannot extend storage duration.
3. For mutable conflicts, split independent fields, finish a read before mutation or collect intended edits for a later pass. Check whether changing operation order alters semantics. Avoid adding runtime borrow checks or locks solely to satisfy compilation.
4. Keep trait bounds limited to operations the implementation needs. Distinguish expected absence from failure and preserve actionable error context through conversions. Audit values retained across asynchronous suspension.
5. Compile representative consumers under supported feature combinations. Test empty input, repeated mutation and error cleanup. Compare allocation counts and retained bytes before accepting a more complex borrowing interface.

Separate crossing a suspension point from escaping the owner's lifetime. Check actual executor bounds and how long a shared allocation remains pinned.

[Worked example and verification](references/guide.md)
