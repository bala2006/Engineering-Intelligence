# A rental that can be returned while a bill is pending

A schema contains active, returned, paid and waived flags. A customer returns equipment while the payment provider is offline. Preventing return until payment succeeds changes inventory truth. Marking paid to permit return changes accounting truth.

Separate possession (reserved, collected, returned) from settlement (open, pending, settled, waived). Return requires collection and a matching asset. It closes possession, records condition and produces a charge instruction in the same local commit. A retry with the original command ID returns the original result. A later correction to condition has a separate revision.

Draw a grid of reachable combinations. Returned plus pending is valid. A settled invoice after a waiver needs a named resolution if an earlier payment later completes. Never overwrite the original settlement fact to make the grid look simpler.

Replay historical events and compare outstanding charges and available assets with a reconciled sample. Generate command sequences around simultaneous returns and late callbacks. If inventory becomes available twice, inspect the conditional version check at the possession owner before changing the billing workflow.
