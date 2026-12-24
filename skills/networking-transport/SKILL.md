---
name: networking-transport
description: "Use when reasoning about network connection lifecycles, transport protocols, framing, backpressure, timeouts and interrupted message delivery."
metadata:
  domain: "networking"
  triggers: "networking|TCP|UDP|QUIC|network transport|socket|sockets|backpressure|message framing|connection pooling|network timeout|packet loss"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Design for partial progress and uncertain delivery

1. State whether the application needs ordered bytes, independent datagrams, multiplexed streams or a higher-level request protocol. Prefer an established client and protocol that satisfy interoperability, authenticated transport and observability requirements.
2. Trace resolution, connection, negotiation, queueing, send, receive and application acknowledgement separately. Use one end-to-end deadline, a cancellation path and bounded queues. Track remaining time across attempts.
3. Define message boundaries, maximum size, handling of partial reads and writes, and the meaning of end-of-stream. Specify who owns each buffer and when flow control pauses the producer. Distinguish receipt by the transport from a committed application operation.
4. Verify fragmented messages, combined messages, delayed consumers, cancellation and disconnect after processing but before response. Reconcile uncertain writes before retry. Record latency by phase, peak queued bytes, throughput and connection reuse.

Reserve capacity before reading a declared body. Count in-flight and queued buffers together. Release credits on cancellation, timeout and consumer completion.

[Worked decision and verification](references/guide.md)
