# A slower first document

A team wants a faster parser because opening a report takes eight seconds. The acceptance criterion is time from selecting a cached report to the first **correct** page being readable. Collect event times on a local sample with the real reader and a large report. Distinguish first paint, first page and all pages indexed.

Suppose the trace shows five seconds waiting for remote metadata, two seconds indexing and one second parsing. Even a zero-cost parser leaves seven seconds if everything remains serial. A two-second target requires reducing or bypassing the metadata wait as well. Check whether metadata gates authorization. If so, never render from cache until access is confirmed. If it only determines sort order, test background enrichment on a versioned snapshot.

Compare the original path to a controlled run with delayed enrichment. Record first correct page, eventual search availability, main-thread stalls and peak memory. Force the document to change while enrichment runs. If the old index appears on the new page, bind publication to a document revision and repeat.

**Decision record** — user-visible boundary, measured breakdown, invalidated assumption, chosen sequence, remaining risks and a threshold for reversing the change.
