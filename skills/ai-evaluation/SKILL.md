---
name: ai-evaluation
description: "Use when validating machine learning pipelines, comparing models, checking dataset splits or monitoring drift."
metadata:
  domain: "ai"
  triggers: "machine learning|model evaluation|dataset|training data|data leakage|model quality|distribution shift|calibration|dataset drift"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Separate a model gain from dataset leakage

1. Define the prediction point, available features, target horizon, action and cost of each error. Inspect label creation and delayed outcomes before choosing a metric. Establish a trivial and a current-production baseline.
2. Choose a split that imitates deployment. Group related records, hold out future periods when forecasting and fit transformations on training data only. Freeze test identities and record exclusions, missing labels and duplicated examples.
3. Select thresholds on validation data using the actual decision cost. Evaluate error slices and calibration alongside aggregate quality. Compare results on the same examples with uncertainty appropriate to correlated groups.
4. Audit surprising gains against leakage and pipeline changes. Reproduce preprocessing from raw inputs through serving. Define monitoring, a rollback threshold and how delayed labels will trigger reassessment.

[Worked decision and verification](references/guide.md)
