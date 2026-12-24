# Resuming an interrupted storage migration

A session reviewing a schema migration has accumulated forty similar logs. The next decision concerns compatibility with the previous application version. The replacement context should let another worker reproduce the one failing transition without receiving the entire transcript.

Record a short handoff containing the migration revision, supported reader versions, test fixture path and exact command, the failing assertion and a count of passing cases. Include dirty paths and who owns them. State whether the migration ran only on disposable data. Record any restrictions on touching production and the criterion for enabling the new writer. Omit private reasoning, unrelated logs and sensitive values.

Suppose the working window has 8,000 tokens remaining. Reserve 2,000 for response and actions, 2,000 for a diagnostic result and 1,000 for a possible correction. The remaining 3,000 can accommodate focused extracts if measured with the same tokenizer. A byte limit from the skill loader controls payload size independently. Avoid presenting it as a precise token count.

**Resume rehearsal**

1. Start from the handoff alone in a disposable worktree. Confirm the recorded revision, local edits and fixture still exist. Rebuild the minimal failure.
2. If the failure disappears, compare versions, flags and fixture contents before declaring a fix. Invalidate stale conclusions.
3. If old-reader compatibility fails, retrieve the actual reader and migration definitions next. Drop unrelated UI guidance where supported.
4. Verify that another operator can identify the next safe action and the unresolved risk without asking for the previous transcript.
