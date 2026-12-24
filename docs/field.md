# How the 1.2 benchmarks were measured

[Model usage and timings](field-results.json) · [Task definitions](../benchmarks/cases/) · [Selection answer key](../benchmarks/selection.tsv) · [Captured model selections](../benchmarks/selection/)

The reference is PR #2 at 59112d7, identical in content to merge e3c7dd8. The 1.2 experiment used the shorter master, cross-domain shortlist and the same 101 methods. Trials ran on Windows with Codex CLI, gpt-6.2-sol, medium effort, ephemeral read-only sessions, memories and web disabled. The controller supplied inputs and registry results inline. No files, answer keys or hidden probes were given to the model beyond the stated task and starter. Scores measure a controlled workflow. Native host activation, device testing and production incidents are outside this experiment.

## Choosing a specialist

Twenty fresh issue descriptions each had a single expected specialist fixed in advance. A shared model call saw the descriptions and domain names, then supplied a domain and 3–6 search terms per issue. For each issue the merged strategy returned the first six entries at most in that domain, in ID order. The new strategy ranked terms across domains and offered up to four. Separate model calls selected one offered ID or NONE in batches of five. The expected IDs were hidden. Count exact matches, including abstentions as misses.

| Measure | 1.1 | 1.2 |
| --- | ---: | ---: |
| First candidate matches | 5/20 | 16/20 |
| Expected ID offered | 16/20 | 19/20 |
| Model chose expected ID | 16/20 | 19/20 |
| Serialized candidate metadata | 20,782 B | 11,915 B |

The new strategy recovered the Vulkan, compiler, CI and responsive layout cases. It missed profiling because the query used critical path and blocking spans, which were absent from the metadata. The model chose observability. After reviewing the guide we added those terms in performance-profiling 1.0.1. Replaying the fixed queries now offers all 20 expected IDs. The 95% score above is the live result before that change. Replaying old choices does not constitute a new model trial.

Run `cargo run --offline --example selection -- score benchmarks/selection` to check the saved choices against today's candidates. To collect new choices with an authorized Codex account use `cargo run --offline --example selection -- MODEL .ei-local/fresh`. This uses nine model calls. Use fresh cases for further blind claims.

## Repairing code

Each workflow got three independent model calls per case, including planning and final solution. Control named disciplines and two acceptance checks. The merged workflow chose one domain then up to two IDs. The compact workflow chose decision terms then up to two IDs. It omitted the domain listing and discarded candidate descriptions before solving. All solutions used the same Rust starter and task in their final call. The two issues ran in opposite arm orders. Six submissions were inspected before isolated compilation and execution. The revised dependency walker was integrated after these live trials and separately tested on 50,000 levels. Timing replays use the revised walker.

| Case | Workflow | Loaded IDs including dependencies | Input tokens | Prompt bytes | Checks |
| --- | --- | --- | ---: | ---: | ---: |
| Build graph | Control | None | 49,507 | 4,682 | 6/6 |
| Build graph | 1.1 | performance-profiling, performance-measurement | 53,196 | 23,557 | 6/6 |
| Build graph | 1.2 | software-algorithms, software-graphs | 52,007 | 18,003 | 6/6 |
| Offline replay | Control | None | 49,736 | 5,909 | 7/7 |
| Offline replay | 1.1 | data-transactions, distributed-delivery | 53,442 | 24,864 | 7/7 |
| Offline replay | 1.2 | data-transactions, distributed-delivery, software-rust | 52,500 | 20,707 | 7/7 |

The graph is adapted from the repository's recursive resolver. Tests cover a 50,000-edge chain on a 256 KiB thread stack, dense dependencies, shared targets, first failure and exact cycle paths. The field-service queue is a constructed production-style exercise covering lazy consumption, account isolation, replay after restart, overflow, rollback on iterator panic and 25,000 successive writes. CI checks the reviewed compact solutions and deliberately broken variants.

The runner counted every prompt's UTF-8 bytes and cumulative input tokens including cached tokens from turn.completed. Repeated host instructions dominate total token usage. The compact arm used 5.3% more input tokens than the unguided control. It also chose an extra Rust body for replay. All arms passed every executable check. One trial per case cannot establish a coding quality gain or generalize to other models.

## Reproduction

Build the release CLI in the current checkout and a separate checkout of 59112d7. The latency command replays the observed two searches and two bundle requests in rotating order. Each operation has one warm-up followed by 50 fresh processes. CLI timing includes process launch and output capture. Registry timing includes loading the index, retrieval and result preparation inside the executable. The reported p50 and p95 are the 25th and 48th sorted samples. Neither includes model inference.

```sh
cargo build --release --locked --offline
cargo run --release --locked --offline --example latency
cargo test --offline --test suite field_trials
```

Live trials require an authorized account, cost model quota and create private local logs. Substitute a fresh output directory, case (build-plan or replay), arm (control, merged or compact), model and absolute CLI path. Use the 1.1 binary for merged. The score command compiles and executes generated code. Review the entire source first and use a disposable isolated machine.

```sh
cargo run --offline --example field -- MODEL .ei-local/trial build-plan compact /path/to/ei
cargo run --offline --example field -- score .ei-local/trial build-plan compact /path/to/ei
```
