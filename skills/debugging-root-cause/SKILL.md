---
name: debugging-root-cause
description: "Use when debugging defects, reproducing crashes or explaining regressions across component boundaries."
metadata:
  domain: "debugging"
  triggers: "debug|debugging|root cause|regression|regression test|crash|bug|broken|fix a bug|trace failure|wrong output|error message|failing command"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Isolate the first incorrect transition

1. Capture the smallest failing input with expected and observed values, revision, configuration and frequency. Record a nearby passing case. Preserve the original failure before reducing it.
2. Trace backward from the visible symptom to the first state that violates a contract. Compare passing and failing runs at the same boundary. If the interval is large, instrument a midpoint and narrow only when the chosen signal distinguishes them.
3. List competing causes and a predicted observation unique to each. Change one factor, keep a negative control and remove noisy probes if they alter timing. When intermittent, control scheduling or capture an event trace before attempting a fix.
4. Repair the earliest violated contract at its owner. Demonstrate the precise failure before and success after, then exercise adjacent inputs, cleanup and previous behavior. A symptom guard alone requires evidence that the guarded state is legitimate.

[Worked decision and verification](references/guide.md)
