# Two workers and a generated API contract

A client and a server need a new optional timestamp field. A naive split assigns each worker its own application while both also regenerate and commit the shared schema. Even clean merges can then combine different generator versions or incompatible nullability assumptions.

The coordinator owns the schema, example payloads, generated files and the final compatibility test. Before parallel edits, freeze examples for an absent field, a valid timestamp and a deliberately invalid value. Decide explicitly whether null differs from absence. Publish a fixture digest and the expected interpretation of all three cases.

- The server worker owns serialization and validation tests. Require a check that a previous client can consume a new response.
- The client worker owns parsing and display tests. Require a check that a new client handles an older response.
- Both return changed paths, fixture digest, exact commands, results and any unresolved assumptions. Neither changes shared generator inputs without coordination.

If a worker discovers that the platform serializes a missing field as null, halt dependent test generation. The coordinator decides whether to preserve omission or amend the contract. Update the fixture digest and rerun affected checks. Preserve unrelated progress.

**Join test** — regenerate once with a pinned generator, inspect the resulting diff, exchange real serialized fixtures in both directions and run a clean build of the combined tree. An independent single-worker path is preferable if the contract is still volatile or the integration work outweighs the parallel time saved.
