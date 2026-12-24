# Verification and measurements

## Scope

Windows and Linux. The release candidate is a standard-library Rust binary. On Windows a clean GitHub clone of c203111 built offline, passed 64 main tests, installed into a path containing spaces and non-ASCII characters, verified and removed all 210 managed files with PATH restricted to System32. The installed executable resolved dependencies, skipped an active document and answered initialize and ei_stats over stdio. The final branch adds a cross-domain regression and a separate review example test. Check [CI](https://github.com/bala2006/Engineering-Intelligence/actions/workflows/ci.yml) for current results. The Linux job exercises install, verify, retrieval and removal inside a minimal Debian container that rejects python and python3 on PATH.

No tracked Python source remains. Rust retains catalog generation, validation, audit, list, route, load, project setup and the eight offline paired exercises. The six Python-language programming fixtures are now Rust tasks. The Java and HTML fixtures remain target-language examples. Earlier Python command syntax, installations and benchmark submission formats are not interchangeable. Keep the old uninstaller for existing projects. No exhaustive parity claim for historic task outputs.

The Unicode 15.0 snapshot in src/words.txt has half-open alphanumeric ranges and full case folds. The native digest test checks all 1,112,064 Unicode scalar values against an independently captured Unicode 15 baseline. For each scalar it hashes the classification byte, UTF-8 case fold and NUL in code-point order. Tokenization deliberately separates Latin technology terms from neighboring scripts and retains attached non-Latin alphabetic signs. Classification and folding parity alone do not prove identical token boundaries across all strings.

## Live host evidence

| Host | Observation |
| --- | --- |
| Codex CLI 0.180.0-alpha.5.1 | Ephemeral model trials used the installed master and Rust CLI via an experiment controller. Direct shell startup failed in the nested client and interactive MCP approval was unavailable. No autonomous tool-use claim. |
| OpenCode 2.2.7 | Native mcp list reported ei connected with a process-local configuration pointing to the installed Rust server. No end-to-end coding session. |
| Gemini CLI 0.29.0 | Authentication missing before MCP enumeration. File installation only. |
| Claude Code, Cursor, Cline, Aider, generic AGENTS.md and manual | Disposable adapter install, verify and uninstall tests only. |

## Controlled trials

Windows, Codex CLI, gpt-6.2-sol, medium effort, ephemeral read-only sessions, web search and memories disabled. Seed unavailable. Same starter, task and final response format within each pair. A received no EI guidance. B received the installed entrypoint, policy, master and registry stats. The model chose one domain and then IDs or NONE. Rust returned descriptions and selected documents. The controller supplied results inline because nested shell and interactive MCP could not operate. This experiment bounds discovery to one round. No background tool or agent was asked to rate its own answer.

Public pilot used one call for A and three for B. The held-out variants used three calls each, including domain and acceptance planning for A. The variants changed the allowed logging enums, duration limit and dependence on outcome, and changed the delivery identity plus conflict behavior during pending delivery. Their additional probes were withheld from the sessions. They are now public and must be replaced for future blind trials.

| Case | A checks | B checks | A input tokens | B input tokens | B chosen ID |
| --- | ---: | ---: | ---: | ---: | --- |
| Public logging | 3/3 | 3/3 | 16,468 | 53,376 | security-logging |
| Public delivery | 3/3 | 3/3 | 16,674 | 53,899 | architecture-modeling |
| Held-out logging | 4/4 | 4/4 | 50,276 | 53,454 | security-logging |
| Held-out delivery | 4/4 | 4/4 | 51,209 | 53,763 | none |

The held-out total was 101,485 versus 107,217 cumulative input tokens, including cached inputs. The 5.65% increase includes host prompts and repeated sessions. Do not use the public pilot to estimate incremental context. The initial model identifiers were unsupported. Shell and MCP pilots and an interrupted catalog-drift run are excluded as infrastructure failures. The controller used the pre-final master and the earlier release binary for the unchanged registry operations. No result measures the later prompt clarification.

Both arms passed 6/6 held-out feature checks, 2/2 preservation checks, and completed 2/2 tasks by executable criteria. Zero observed regressions. Both identified blocklist leakage and the two order-state bugs. Baseline also explicitly called out missing field validation. The guided logging submission implemented validation without explicitly naming the original validation bug. Conservative manual bug attribution is 4/4 versus 3/4. Both designed a single stored order with a pending event, released the store borrow before calling the receiver and documented the acknowledgement window. Both used a fresh allowlist and described downstream logging checks. This is a non-blind author inspection. There is no independent architecture or security score and no measured quality gain.

One of two held-out trials selected a relevant specialist. The delivery trial chose backend, saw no fitting candidate and requested no body. No clearly unrelated bodies were loaded. The revised master now calls for cross-domain search on a miss. A Rust test verifies the alternate search reaches distributed-delivery. The updated instruction has not been independently evaluated with a model. A two-pair result does not establish general effectiveness.

## Retrieval

Run `cargo run --release --offline --example discovery`. Twelve fixed task summaries yielded 7/12 expected IDs in legacy automatic plans. With evaluator-supplied domains and query terms, first-page candidate recall was 12/12. These measure different inputs. Neither is autonomous AI selection accuracy. Across 120 in-process release get operations on Windows, including catalog parsing, file reads and JSON serialization, p50 was 2.059 ms, p95 2.421 ms and median response 1,387 UTF-8 bytes. OS caches could be warm. Process startup and model time excluded.

## Reproduce the live experiment

Use only an authorized Codex account and an empty output path. Live calls consume quota. Keep raw session logs private. Run from a reviewed checkout with the same model available.

```sh
cargo build --release --locked --offline
cargo run --offline --example paired -- gpt-6.2-sol trials --held-out
```

Inspect every generated source file before executing it in a disposable isolated environment. Then run `cargo run --offline --example paired -- score trials --held-out`. Omit --held-out on both commands to reproduce the public pilot. Score prints one outcome per submission, with None meaning no failed assertion for the named check. Sum turn.completed usage.input_tokens across all case-arm JSONL files, including discovery and planning. The output directory must be private and outside version control. See [blinded protocol](../benchmarks/README.md) for an independent review.
