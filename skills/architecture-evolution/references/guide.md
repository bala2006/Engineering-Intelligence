# Move a product search index

The existing index returns stable product IDs in relevance order, with regional visibility filtering. A replacement can improve ranking while changing which products appear. Separate exact requirements (visibility, availability, price currency) from tolerances (relative order). Comparing only top-ten overlap could hide a forbidden result.

Build the new index from a consistent snapshot with a change watermark. Apply later updates, including deletions, in revision order per item. Replaying an older update after a deletion must leave the product absent. Preserve tombstones until no older replay can arrive.

Mirror a bounded sample of reads with isolated quotas. Compare filtered identities, empty-result rate, latency distribution and indexing delay. Serve one stable region first if its catalog exercises representative languages and filters. If mirroring doubles shared load, use recorded sanitized queries offline.

Rollback means pointing readers back to the still-current original index. Prove this by inserting, changing and deleting a sample during the trial, then reading through each path. Retire old indexing only after a tested rebuild from current authoritative data and a defined incident recovery time.
