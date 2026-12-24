---
name: testing-contracts
description: "Verify interfaces across components, versions and persistence boundaries. Use when mocks pass but actual clients or dependencies may behave differently."
metadata:
  domain: "testing"
  triggers: "contract tests|contract testing|integration tests|integration testing|consumer driven|provider verification|compatibility matrix|mock server|wire compatibility|schema compatibility"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Exercise both sides of an interface

1. Name the producer, consumer, contract owner and supported version combinations. Record wire or storage details that affect behavior, including optional fields, units, unknown values, ordering, timeout semantics and retry identity.
2. Derive examples from independent consumer expectations and approved synthetic data. Verify that the real producer can emit or accept them. Then pass the serialized result through the actual consumer decoder, configuration and error mapper.
3. Use doubles to force rare transport conditions. Include the real dependency where serialization, database constraints, transaction isolation or version negotiation determines correctness. Isolate test state with unique fixtures, bounded readiness checks and cleanup even after failure.
4. Cover both upgrade orders, retries, cancellation and incompatible changes. Distinguish syntactic validation from semantic agreement by checking downstream effects. Version fixtures with the relevant contract and rerun affected consumers when it changes.

[A migration from omitted to nullable](references/guide.md)
