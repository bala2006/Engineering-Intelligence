# A slow model initialization causes restart loops

A prediction service loads a large model before accepting traffic. The cold path takes 95 seconds in a constrained test container. A liveness probe begins immediately and reaches its failure threshold after about thirty seconds. The new version never receives traffic and old replicas remain overloaded.

Inspect container termination reasons, exit codes, memory events, initialization timestamps and orchestrator events. Distinguish a probe-triggered restart from memory exhaustion. Increasing a timeout cannot help a container whose working set exceeds its limit.

For Kubernetes, a startup probe can gate liveness and readiness during initialization. Use observed cold-start variation to size its budget. A readiness failure can remove an instance from normal service traffic while allowing it to recover. Reserve liveness failure for a persistent local fault that a restart can resolve. Test the behavior on the deployed version. [Kubernetes probe semantics](https://kubernetes.io/docs/concepts/workloads/pods/probes/)

Suppose traffic peaks at 600 requests per second and each healthy instance sustains 100 within the latency target. Six instances leave no margin. With a planning target of 75% utilization, retain eight ready instances. A rolling update with one unavailable instance needs additional capacity first. Budget memory for initializing and terminating containers, including any double allocation during model replacement.

**Exercise** — delay model initialization in a test deployment, then interrupt an optional downstream dependency. Confirm the startup delay prevents premature traffic, the optional outage causes no restart cascade and the previous revision continues serving. Drain one container during an in-flight request and check completion or safe redelivery before its termination deadline.
