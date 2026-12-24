# Testing an all-or-nothing import

A team requests complete line coverage for a CSV importer. The critical promise is that a rejected file never changes the live inventory. A parser test can exercise every branch and still miss a transaction that commits the first batch before rejecting the second.

Draw the boundaries from bytes to rows, rows to validated operations and operations to committed state. For the parser, use small cases for quoting, empty fields, newlines, encoding errors and exact limits. For domain rules, include duplicate identifiers, missing columns and conflicting quantities. Derive expected values from fixed examples rather than calling the production parser inside assertions.

Against a disposable instance of the supported database, preload a sentinel row and force failure immediately after the first batch. Read through a separate connection after rollback. Compare rows, audit events and externally visible counters with the initial snapshot. Include a successful file crossing the same batch boundary so a disabled writer cannot satisfy the rollback test.

At the user boundary, verify one successful import and one actionable rejection. If browser execution is expensive, leave the full input matrix at lower levels. Rehearse an early commit in a throwaway copy and check that the integration test catches it. Keep a short record linking each promise to its detecting test and any excluded platforms.
