# Latest events for one account

A page loads the last 50 events ordered by descending timestamp. The plan scans a global time index and filters by account. For a busy account it stops quickly. A quiet account may require scanning millions of unrelated entries.

Test a composite index beginning with account and followed by time and a stable event ID in the required order. Compare rows examined, buffer reads, sort memory and execution duration with the same inputs. A covering index can save lookups but including a large event body may cost more than 50 row fetches.

For deeper pages, replace large offsets with a cursor on time and ID, preserving tie order and the account boundary. Define behavior if new events appear between requests. If the UI also demands an exact total, measure that query independently.

Seed one hot account and many sparse ones with timestamp ties. Compare the full ordered ID sequence with a reference read. Replay representative inserts and measure write tail latency and index growth. Drop the candidate in staging if a small read gain breaches the write budget.
