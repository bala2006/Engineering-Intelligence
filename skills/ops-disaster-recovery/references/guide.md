# A valid database backup still produces invalid orders

An order service stores invoices in object storage and order rows in a database. Every completed order must reference an existing immutable invoice version. A database restore alone can pass consistency checks while leaving those references broken. Define success across both stores, the service that reads them and the event consumers that update customer history.

Assume an interruption at 14:00 UTC. The latest verified database checkpoint is 13:56 and invoice replication is complete through 13:53. If both systems can be restored to a consistent 13:53 checkpoint, the potential loss window is seven minutes. A five-minute recovery point objective fails even if the database alone appears compliant. Prove the cutoff using recorded transaction identifiers and a consistency check rather than relying solely on wall-clock timestamps. [AWS Well-Architected recovery planning](https://docs.aws.amazon.com/wellarchitected/latest/reliability-pillar/plan-for-disaster-recovery-dr.html)

Provision an isolated recovery environment. Restore the compatible application revision and configuration, reconstruct both stores, then verify invoice versions for every completed order in the test set. Compare totals and event positions. Run a synthetic transaction against isolated dependencies without sending real notifications or payments.

If provisioning takes nine minutes, restoration eighteen and validation plus traffic rehearsal eight, sequential recovery requires thirty-five minutes. Against a thirty-minute objective, measure whether provisioning can safely overlap independent restore preparation. A warm standby costs more and still needs independent backups for logical corruption.

**Failback test** — simulate the old primary returning after recovery. Keep it isolated from writes, reconcile divergence under an approved policy, then test transfer of authority and verify no duplicated events. Preserve the drill logs and identify which objective missed its target.
