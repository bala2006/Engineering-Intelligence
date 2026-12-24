---
name: testing-strategy
description: "Design a risk-based verification plan. Use to choose test levels, establish regression coverage or decide which evidence is sufficient to release."
metadata:
  domain: "testing"
  triggers: "testing|test strategy|test plan|test coverage|regression prevention|test suite|unit tests|end to end tests|acceptance criteria|verification plan|write tests|add tests"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Allocate tests by the failure they can detect

1. List observable promises and consequences of violating them. Rank failures by impact, likelihood of change, reversibility and how quickly users would notice. Mark assumptions such as clock rules, persistence guarantees and supported configurations.
2. Choose the least expensive level that exposes the real failure. Use pure tests for value transformations, component tests for state transitions, integration tests for boundary semantics and full workflows for a few consequential journeys.
3. For each critical assertion define the input, expected outcome from an independent source, observable side effects and cleanup. Include a boundary, a rejection and a previously valid path. Control time, random seeds and state explicitly.
4. Show that each new guard can fail for its intended reason. Compare against the faulty revision or change one behavior in a temporary copy. Report uncovered risks, skipped environments, flaky checks and the remaining gap between automated evidence and release acceptance.

[Worked allocation for bulk imports](references/guide.md)
