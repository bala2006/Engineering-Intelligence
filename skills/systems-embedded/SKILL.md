---
name: systems-embedded
description: "Use for microcontroller firmware, interrupt handlers, peripheral buffers, deadline analysis and hardware-in-the-loop validation."
metadata:
  domain: "systems"
  triggers: "embedded systems|embedded firmware|microcontroller|firmware|RTOS|interrupt handler|DMA|real time scheduling|hardware in the loop|ISR|bare metal"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Bound execution time and buffer ownership

1. Establish the exact board revision, peripheral configuration, clock rates, memory map, compiler options and supported runtime. Derive deadlines from the producer's maximum rate, available buffering and acceptable loss. Include wake-up delay and interrupt masking.
2. Draw ownership transitions between hardware, interrupt handlers and tasks. Verify alignment, cache coherence, atomicity and memory ordering using the specific platform documentation. Keep interrupt work bounded and defer blocking operations to a suitable task.
3. Budget stack, static storage, queue capacity and worst-case scheduling interference. Choose a documented overflow policy. Expose dropped sequence counts and reset causes. Plan safe initialization, power interruption behavior and recovery before hardware changes.
4. Test logic on a host, timing on the actual target and reset handling on a controlled bench. Compare the optimized build with measured deadlines. Preserve firmware identity, traces and instrument overhead.

A completion notification does not transfer indefinite ownership. Reject expired descriptors and prove the remaining access finishes before hardware reuse.

[Worked decision and verification](references/guide.md)
