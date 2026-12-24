# The endpoint with three implementations

A report says the mobile client still receives obsolete labels. A search finds a local mock, a generated SDK and a server handler. Editing all three would conceal the actual compatibility issue.

Start with the affected build flavor and a redacted response fixture. Follow client registration to the configured base URL and request version. Match that path to the server route registration. Inspect the source schema that owns the generated SDK, including its pinned generator version. Compare the checked-in fixture to the payload at the service boundary.

- If the service emits the wrong label, locate the mapping from stored value to response. Check whether old clients distinguish display labels from stable identifiers before changing it.
- If the service emits the correct value but the SDK drops it, inspect deserialization and the schema version in the lockfile. Regenerate only with a verified invocation and review all generated differences.
- If only local preview fails, find the fixture selector and reproduce with the shipping configuration. Avoid shipping server changes to correct preview content.

Suppose the smoke test passes after editing the mock. Remove that experimental change in the disposable copy and repeat against the configured server fixture. A pass restricted to preview rules out a production fix.

Leave a short trace linking build variant, registration, schema, consuming field and test. State which boundary was observed directly, which remains inferred and what concrete observation would resolve the remaining uncertainty.
