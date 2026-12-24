# Green tests, stale export

A formatter fix passes tests but the downloaded CSV still lacks a column. Verify the fixture, export job ID, commit, worker build and object generation time. Read the raw file independently of spreadsheet import settings.

Run an isolated export with a unique row value through the actual job entry point. If the new value is missing, investigate stale selection or output reuse. If present with the old header, compare the worker's registered writer against the formatter under test. If the raw header is correct, inspect import mapping before changing generation again.

Suppose the worker binds an older writer at startup. Restart only a disposable worker with the intended artifact and repeat. When rolling out, account for queued jobs pinned to older schemas. Do not silently rewrite existing exports. Choose regeneration only for users who need it and only under an explicit policy.

Replace the formatter-only acceptance check with a job-level fixture that checks exact header, row order and raw file identity. Keep the unit test for fast feedback. Report the worker versions exercised, any remaining old jobs and the status of existing files.
