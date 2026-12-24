---
name: data-pipelines
description: "Use when designing ingestion, batch or streaming transformations, backfills, lineage and checks that reconcile source events to published results."
metadata:
  domain: "data"
  triggers: "data pipeline|data pipelines|ETL|ELT|backfill|data engineering|event time|watermark|stream processing|data lineage|batch processing|data warehouse"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Publish reproducible results across replays

1. Specify the output grain, business key, event identity, timestamp semantics and correction policy. Version input schemas, transformation logic, source boundaries and destination partitions. Distinguish ingestion time from event time and define the reporting timezone.
2. Choose bounded batches when freshness permits. For streams, define window completion, late arrivals, replay horizon, duplicate handling and state retention. Decide whether downstream readers consume updates or immutable snapshots.
3. Validate records before aggregation. Quarantine invalid rows with reason codes and restricted diagnostic evidence. Keep independent counts of read, accepted, duplicate, rejected and deferred inputs. Publish a validated partition atomically where supported.
4. Replay a fixed source slice twice. Simulate interruption after publication but before checkpointing. Reconcile keys and totals against an independent calculation. Verify that retry, late data and concurrent backfill do not expose duplicate or partial results.

Bind a publication ID to immutable input boundaries, transform version and output digest. Reconcile against committed history before retrying a missing checkpoint.

[Worked decision and verification](references/guide.md)
