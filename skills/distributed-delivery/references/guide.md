# Issue one shipment per paid order

An order transaction records a paid revision and a pending shipment instruction. The dispatcher sends it. A timeout leaves two plausible realities. The carrier never received the instruction, or the carrier accepted it and the response was lost.

Pass a stable shipment request ID across all attempts. If the carrier supports lookup by that ID, reconcile before retry when uncertain. If it offers neither deduplication nor lookup, quarantine ambiguous results for operator resolution. Blind retries risk shipping twice. Marking every timeout failed risks dropping a valid shipment.

A worker lease prevents routine overlap. It cannot stop a paused worker from resuming after expiry. Include a conditional lease generation on local acknowledgment and rely on the receiver's operation identity for external deduplication. Track the oldest unresolved message and repeated conflict counts.

Use a local carrier double that persists acceptance, then drops its reply. Restart the dispatcher and assert exactly one accepted shipment, one final local acknowledgment and a visible audit history. Repeat with a changed address under the same ID and require explicit conflict handling.
