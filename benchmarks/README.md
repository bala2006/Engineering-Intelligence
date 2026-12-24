# Paired engineering benchmarks

These exercises test the effect of adding **one dynamically selected context** to the same agent and task. They do not require a model API. The operator supplies comparable sessions and an independent reviewer. The suite never calls an agent, reads credentials or substitutes mock outputs for measured outcomes.

Use Python 3.10+ from the repository root. The Android exercise additionally needs JDK 11+ via `JAVA_HOME` or PATH. Browser inspection of the UI is part of human acceptance.

| Case | Submitted artifact | What the executable checks cover |
| --- | --- | --- |
| android | Picker.java | Plain Java controller for a retained ViewModel, rotation, reentrancy, stale results |
| architecture | orders.py | Retry after missing acknowledgment, idempotency, conflict rejection |
| debugging | search.py | Repeated queries, stale responses, failure recovery |
| game | clock.py | Bounded fixed-step simulation, time conservation, invalid deltas |
| maintenance | config.py | Compatibility, unit migration, caller warnings, conflicting keys |
| performance | ranking.py | Stable stream ranking, empty requests, peak traced allocation and timing |
| security | audit.py | Explicit privacy schema, valid types, input preservation |
| ui | news.html | Native form contract, labels, descriptions, viewport metadata |

## Check the instruments

```sh
python -m benchmarks list
python -m unittest discover -s tests -p "test_benchmark*.py" -v
python -m benchmarks overhead --repeat 3
```

Each original fixture must pass a preservation check and fail two requested behavior checks. Each [reference implementation](references/) must pass all three. Missing Java skips only the Java control test. These controls demonstrate sensitivity to the supplied changes. They do not measure agent performance or satisfy the full human rubric.

`overhead` launches one fresh Python loader process per task per repetition, printing JSON with wall milliseconds, UTF-8 bytes, content hash, loader notes and host details. This includes process launch and file reads. OS caches may be warm. No model token estimate is inferred from bytes.

## Run one pair

1. Pin the checkout and interpreter versions. Predeclare task mix, trial count, time and token budgets, tools, model settings and stopping criteria. Keep the run directory outside the agent workspaces and outside version control. The following example uses a local ignored directory.

   ```sh
   python -m benchmarks prepare debugging .ei-local/pair-01
   ```

2. The operator keeps `assignment.json`, `context.md`, probes, rubric and references private. Run arm **a** then **b** in fresh isolated sessions. Assignment of the framework arm is randomized and saved. Copy only that arm's two files to a clean environment outside this checkout with no inherited agent rules, memory, network, reference access or previous conversation. Use the same runtime, tools and limits for both. Use identical system instructions except for appending the exact contents of `context.md` as guidance in the designated arm.

3. Use this shared prompt in each session.

   > Complete TASK.md by editing the supplied implementation in place. It must work as a standalone file with standard libraries. You may add tests and notes separately. Keep TASK.md unchanged. Report the defects you identified, evidence, choices, verification results and limitations.

4. Save complete outputs and observed cumulative input-token counts in private records. Copy each reviewed submission, tests and notes back into its arm directory. If an agent times out, retain the last valid snapshot or unchanged starter, mark acceptance false and record the timeout. A missing deliverable cannot earn acceptance. Record all trials, including failures.

5. **Run checks only on inspected, trusted code in an expendable isolated environment without credentials, network access or sensitive files.** The checker executes submissions. A temporary working directory and a 30-second subprocess timeout provide no security boundary. Set resource limits in the host. Only the named implementation file is copied for automatic checks. Run additional candidate tests separately under equivalent isolation.

   ```sh
   python -m benchmarks check .ei-local/pair-01
   ```

   A failure returns nonzero. If `checks.json` exists, inspect it for assertion failures or compilation errors. A missing file indicates an incomplete run. Archive evidence before retrying. Treat infrastructure failures separately and rerun both arms after correcting the environment.

6. Give a blinded reviewer the work products and [rubric](RUBRIC.md). Fill the generated `review.json` with Boolean judgments and supporting evidence for each arm. Record nonempty strings for model/version, harness/version, settings, seed, tools, budget, environment (OS, CPU, runtimes), framework revision and reviewer. Use the same seed within a pair, vary it across trials, or write `unavailable` if unsupported. Record cumulative input tokens, including cached inputs counted once per request, from the same telemetry source in both arms. If unavailable, leave null and fill `tokens_unavailable_reason`. Do not include private reasoning, secrets or raw customer data.

   ```sh
   python -m benchmarks report .ei-local/pair-01
   ```

   Pass additional pair directories to combine independent trials. The reporter rejects repeated IDs, mismatched profiles, incomplete ratings and drift in assignments, supplied guidance, exercise files, implementation files and check logic. Hashes help detect accidental changes. Protect original artifacts separately because operator edits and review judgments are trusted.

## Interpret the report

JSON includes individual arms and paired means. Delta is framework minus baseline. Rates range from zero to one. Lower is better for regressions, workload time, tokens, loader time and bytes. Other metrics favor higher values.

| Key | Measurement |
| --- | --- |
| correctness | Fraction of the two feature probes passing |
| test_pass_rate | Fraction of all three probes passing |
| bug_detection | Fraction of the two seeded causes identified with evidence |
| regression_rate | Fraction of preexisting preservation probes now failing |
| architecture_quality | Mean of structure and maintainability judgments |
| security | Mean of data and scope safety judgments |
| workload_ms | Median of seven timed 30000-row ranking calls after one warm-up, only for passing performance submissions |
| task_completion | All executable checks pass and reviewer accepts all requirements |
| input_tokens | Observed cumulative input from session telemetry |
| load_ms / context_bytes | One-time framework loader cost and emitted guidance size, zero in the baseline |

Every metric has its own paired sample count. Missing measurements are excluded in pairs. Compare workload timings **only** among correct submissions and report how many failed. Inspect results per task before pooling. The mean weights each pair equally, so use balanced repetitions. Report spread, execution order, missing observations, reviewer disagreements and hardware details. A single pair cannot establish a general improvement. Public exercises may be familiar to models. Hold out additional unseen tasks before promotion.

The Java probe cannot verify Android SDK integration or device lifecycle behavior. HTML parsing cannot establish visual quality, keyboard behavior or accessibility. Game timing does not establish GPU frame pacing. Static check counts and small-sample rubric scores have limited resolution. Attach independent evidence for broader claims.
