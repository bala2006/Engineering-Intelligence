# Building a generated client under a deadline

An API schema feeds a client generator. A consumer build uses the generated client. Documentation examples can be checked independently until final compilation. Assume a twelve-minute budget and one machine capable of running one memory-heavy build at a time.

| Step | Dependency | Expected duration | Evidence |
| --- | --- | --- | --- |
| A | Approved schema revision | 1 min | Parsed schema digest |
| B | A | 3 min | Generated package and generator version |
| C | B | 4 min | Consumer test results tied to package digest |
| D | A | 2 min | Example syntax checks |
| E | C and D | 2 min | Clean integration build |

The longest path is A, B, C, E at ten minutes. Run D alongside B only if the example checker reads the same frozen schema and uses little memory. Parallelizing two large builds may cause paging and consume the two-minute margin. With a single worker all five tasks take twelve minutes, leaving no room for uncertainty.

When B reports success, verify that the package was produced in this run and matches A. A stale artifact from an earlier build invalidates C even when C passes. If the schema changes, rerun all descendants of A. If only the example text changes, repeat D and E while retaining verified client tests.

**Recovery exercise** — make D fail once. C can still produce useful evidence. E must remain blocked until D passes. Report the client results independently and preserve the remaining deadline for integration. Never shorten the schedule by dropping a required check silently.
