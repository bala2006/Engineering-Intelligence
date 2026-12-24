# Does a routing change help on short tasks?

A proposed router loads one extra diagnostic skill whenever a task mentions a crash. The hypothesis is that more crash fixes pass the hidden test suite. The cost limit is an agreed increase in loaded bytes and wall time. A separate maintenance set measures whether unrelated tasks accidentally receive debugging guidance.

Prepare matched task snapshots. Verify that the baseline tests fail for the intended reason, and that a reference repair passes them. Use identical time limits for both arms. Count a timeout as incomplete under the preregistered rule. If an evaluator crashes, report the missing pair and repeat both arms only under a rule established in advance. Keep the original artifacts.

**Illustrative paired counts**

| Outcome on twelve tasks | Count |
| --- | --- |
| Both succeeded | 6 |
| Only revised router succeeded | 3 |
| Only original router succeeded | 2 |
| Both failed | 1 |

This hypothetical run changes success from eight to nine out of twelve. The net gain of one hides two regressions. Five discordant pairs give little evidence of a stable effect. Inspect those five cases before recommending adoption. Report per-task overhead distributions including failed runs. Separate loader CPU time, agent tool latency and total completion time.

If the two regressions occur in maintenance tasks where crash reports are only inputs, refine activation criteria on development cases. Freeze the revised rule and retest on an independent task set. Do not present the illustrative counts, tuning set or successful smoke tests as measured general agent improvement.
