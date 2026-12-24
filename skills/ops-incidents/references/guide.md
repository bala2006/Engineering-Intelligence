# A checkout queue keeps growing after a deployment

At 09:00 UTC an ordering service begins receiving 120 requests per second while completing only 80. Ten minutes later the backlog has grown by roughly 24,000 requests. Customer-visible timeouts are rising, but the service reports a high success fraction for completed jobs. Including unfinished requests changes the impact assessment.

The coordinator names an operations owner and an update owner. Record the exact deployment revision, affected regions, queue age, timeout totals and first customer report. Keep hypotheses separate from observed facts. A recent rollout is a lead to investigate. Verify that the affected population actually received it. [Google SRE Workbook on incident roles](https://sre.google/workbook/incident-response/)

Compare rollback with disabling an expensive optional action. If the previous binary cannot read newly queued records, rollback may strand work. A reversible feature switch can be safer if the omitted step is genuinely optional and can be replayed. Obtain the required approval. Change one cohort, record the time and compare service rate and error distribution against the rest.

Suppose processing rises to 160 requests per second. With arrivals still at 120, the expected drain time for 24,000 jobs is ten minutes. Monitor actual drain and oldest job age. A rising retry count or a hot partition can invalidate the estimate.

**Closeout checks** — verify a newly submitted order and an older queued order both reach the expected state exactly once. Confirm affected regions recover, delayed tasks are reconciled and a named owner will test the service under retry pressure. Include what detected the incident late and how to measure the proposed improvement.
