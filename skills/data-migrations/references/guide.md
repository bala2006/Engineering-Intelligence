# Split a display field without guessing identities

An account table stores one display name. A new UI accepts a preferred name and an optional family name. Splitting on whitespace would corrupt many valid names and discards the user's chosen formatting.

Add optional structured fields and a provenance marker. Render the original display value until the user supplies structured information. When an old client edits the display value, preserve the structured data and flag a conflict or invalidate the derived representation under an explicit product rule. Do not assume edits commute.

Test old and new writers against expanded schema. If a backfill computes normalized search keys, include a source revision in the conditional update. Persist failed row IDs with safe reason codes. Restart at the last committed key and separately sweep concurrent inserts.

Compare visible names before and after across multiple scripts, repeated spaces, single names and empty fields. Verify restoration from a pre-change backup followed by migration. If structured edits cannot be represented losslessly by the old binary, rollback retains the expanded storage and disables editing until reconciliation.
