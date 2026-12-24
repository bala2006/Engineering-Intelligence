---
name: testing-properties
description: "Derive independent correctness oracles using property-based, metamorphic and differential testing. Use for algorithm replacements and large input spaces."
metadata:
  domain: "testing"
  triggers: "property based|property testing|differential testing|metamorphic testing|randomized tests|reference oracle|test oracle|generated test cases|shrink counterexample|equivalence testing"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Search beyond fixed examples

1. Define valid inputs, observable equivalence and permitted variation. For small domains enumerate exhaustively. For larger ones combine representative distributions, boundaries and deliberately constrained combinations that would otherwise be rare.
2. Choose a structurally independent oracle. Compare an optimized implementation with a slower direct model on small inputs. If no complete oracle exists, derive a relation between related executions such as idempotence or conservation. State the relation's preconditions.
3. Capture the seed, generator revision, environment and exact failing values. Reduce input size while preserving validity and the same failure classification. For stateful sequences, preserve prerequisites and reset the environment for every replay.
4. Resolve disagreements against the specification. Both implementations can share a defect. Save the smallest explanatory example as a permanent test, rerun the broader sample and verify that the generator actually reached the target cases.

[Worked example with interval normalization](references/guide.md)
