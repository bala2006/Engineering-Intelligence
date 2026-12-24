# A cursor that loses rows

A feed claims every record is returned once because each request advances the last timestamp. Build a stable fixture with two rows at time 4 and one at time 5. A page of size one ends on the first 4. Selecting times strictly greater than 4 skips the second row. Selecting greater than or equal to 4 can loop.

Order by an immutable pair of timestamp and unique ID. Advance by lexicographic comparison on the **same pair**, using the same direction and collation as the display order. Each step then removes a nonempty prefix from a finite remaining set. That establishes progress and disjointness for a fixed snapshot.

Check the assumption. With concurrent insertion behind the cursor, a live feed can still omit new records. Use a consistent snapshot if the contract is a complete export. For an interactive feed, document refresh semantics and compare the cost of holding a snapshot against that weaker promise.

Enumerate small fixtures with repeated timestamps and every page size from one through the fixture length. Concatenate pages and compare the entire ordered sequence to a single reference sort. Checking counts alone misses a duplication paired with an omission.
