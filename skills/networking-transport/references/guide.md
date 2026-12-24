# Reading a length-prefixed stream correctly

A legacy device emits a four-byte unsigned length in network byte order followed by a payload. The documented maximum payload is 64 KiB. TCP provides ordered bytes. One sender write need not correspond to one receiver read. [TCP specification, RFC 9293](https://www.rfc-editor.org/rfc/rfc9293.html)

Use a parser with two explicit states. Accumulate exactly four header bytes before decoding the length. Check the limit and decide whether an empty payload is legal from the protocol contract. Accumulate the declared number of payload bytes, emit a complete message and preserve any remaining bytes for the next header. End-of-stream during either incomplete state is a truncated message. A clean close at a frame boundary has different semantics.

Test a five-byte payload with the header split across four reads and the final payload bytes arriving with the next complete frame. Repeat with every possible split point and a deterministic randomized partition. All accepted partitions must yield identical messages. Check that the parser rejects a declared length above the limit before allocating the payload.

If the consumer stalls, a queue of 32 maximum-sized payloads retains 2 MiB before overhead. Multiply that by the upper bound on concurrent connections. Bound both per-connection and global buffering. Pause reads or reject additional work using documented transport behavior. Resume only when enough capacity returns to avoid oscillation.

For a request that changes state, a lost reply leaves the peer's outcome unknown. Reconnect under the remaining deadline, query the application operation ID if supported and retry only under a proven duplicate-handling contract.

## Boundary case

A 4 MiB payload pool holds 64 maximum frames. If 63 are queued and one is only partially received, the next 64 KiB declaration must wait. Reserve the entire frame atomically before accepting body bytes. Transfer the reservation to the queue without reacquiring it. Release once on cancellation or final consumption. Impose an absolute frame deadline so a trickle cannot hold a reservation forever. Budget headers, allocator overhead and transport buffers separately. With 65 slow peers, cancel one and verify exactly one new reservation can succeed. Repeat with two half-size requests and concurrent cancellation.
