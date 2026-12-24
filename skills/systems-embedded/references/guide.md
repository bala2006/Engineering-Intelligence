# Two buffers and a missed acquisition deadline

A sensor supplies 16-bit samples at 20,000 samples per second. Its DMA engine fills alternating blocks of 256 samples. Each block occupies 512 bytes and takes 12.8 milliseconds to fill. With two buffers, once a block is complete the consumer has roughly one block interval before hardware reuses it. Describing the total buffer capacity as 25.6 milliseconds of available processing time would be misleading.

Record a completion sequence number and buffer identity in a short interrupt handler. Notify the processing task through a mechanism explicitly supported in interrupt context. Check whether the peripheral requires status bits to be acknowledged in a particular order. Consult the board's reference manual and runtime documentation before selecting operations. [Zephyr interrupt handling](https://docs.zephyrproject.org/latest/kernel/services/interrupts.html)

Suppose scheduling delay reaches 4 milliseconds and worst observed processing takes 10 milliseconds. The combined 14 milliseconds exceeds the reuse interval. Moving samples into an owned queue can shorten the period a DMA block is borrowed, at the expense of memory bandwidth and storage. A deeper queue accommodates bursts but cannot fix a consumer that is slower on average than the producer. Define what to discard when the queue fills and surface a measurable loss counter.

**Bench test** — use a known incrementing input pattern. Vary competing work, enable the intended cache configuration and record completion-to-release latency, gaps and stack headroom. Confirm no worker reads a block after return to hardware. Pause the worker long enough to exercise overflow and verify recovery. Label worst observed time as a measurement, reserving hard real-time guarantees for a justified bound.

## Boundary case

At t = 0 DMA finishes A and starts B. At 12.8 ms B completes and DMA starts overwriting A even if its notification is still queued. A worker waking at 12 ms with a bounded 1 ms copy cannot safely start it. Include interrupt jitter, cache work and preemption in the bound. Drop and count the expired block under a lossy contract. For lossless acquisition, provision more time or use supported hardware flow control before exhaustion. A generation check after the copy cannot make overlapping access safe. Delay two interrupts and check for coalesced status bits before treating interrupt count as a sample count.
