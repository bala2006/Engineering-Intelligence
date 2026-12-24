# When a build submission times out

A hosted build consumes a scarce runner slot. The agent uploaded an artifact and requested a build, but the tool timed out before returning a build ID. Repeating the request immediately may start a second job. A successful upload proves only that the artifact exists.

Use the recorded project, revision, artifact digest, submission time and provider-supported operation identifier. Check the build queue through a read-only operation. Include pending, running and completed records. Allow for documented indexing delays within a fixed time budget.

| Observation | Next action |
| --- | --- |
| One matching job | Attach to that job and verify its artifact identity. |
| Several candidates | Compare caller, inputs and operation history. Leave other jobs untouched. |
| Explicit rejection | Read the error and correct the specific input or resource constraint. |
| No record and uncertain delivery | Reconcile through the documented request mechanism. Without safe repeat semantics, pause further submissions. |

For a provider that documents idempotent retries, preserve the original key and exact request. Confirm the key is valid for the current time window. If the payload must change, treat it as a new operation after resolving the first submission.

**Test the recovery path** using a local fake provider. Let the first call create a job and lose the response, then hide the job for one queue read. The workflow should discover exactly one job, avoid duplicate requests, retain the matching artifact and end with a verified build result or a clearly bounded pending state.
