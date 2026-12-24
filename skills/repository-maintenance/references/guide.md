# The cost of silently changing units

A cache library accepts a numeric capacity in whole kilobytes. New callers need byte precision. An in-place reinterpretation would silently shrink existing caches. A convenience conversion that multiplies both old and new values would inflate memory allocation. Check whether the old implementation uses 1000 or 1024 bytes per unit by reading the allocator path and an existing fixture.

Introduce a distinct byte field and normalize once into the established allocator unit. Preserve the existing default when neither field is supplied. If both are present, compare normalized values. Accept agreement only if the contract permits dual specification. Reject conflicts clearly before allocation. Decide how zero, negatives, fractional inputs, booleans and values beyond the allocator's range are handled.

Test a valid legacy value, an exact new value and an unchanged default against the previous release. Verify that reading the same configuration twice leaves the caller's object unchanged. Observe warning count and location with an isolated warning collector so global filters cannot hide duplicates.

Document a conversion example using the verified multiplier. Track adoption with aggregate counts if permitted, without collecting configuration contents. If telemetry is unavailable, rely on a published support window, downstream compatibility tests and explicit maintainer review. For rollback, retain the legacy reader and avoid writing a new-only representation to files still shared with older clients.
