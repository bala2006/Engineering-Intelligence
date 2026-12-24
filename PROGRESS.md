# Engineering Intelligence · progress and agent handoff

## Current paused checkpoint — 24 December 2026

Work stopped immediately at the user's request. The user has since authorized publishing this checkpoint as a draft PR. The in-progress Rust migration remains incomplete and is not ready to merge or release.

Fresh pre-publication verification: `cargo fmt --all -- --check` and `cargo clippy --offline --all-targets` succeeded; `cargo test --offline --no-fail-fast` passed all 53 tests. A prior differential run against the Python baseline processed 23,329 requests; its repeat run reported no plan, text or judged-page differences. Unicode word splitting still differs for 19 code points.

Remaining work before merge: finish the migration and its repository documentation/CI as scoped; obtain the interrupted skill reviews and held-out routing evaluation artifacts; perform the clean-clone audit; and resolve the known Unicode word-splitting differences. Do not treat the draft PR as a completed migration or release.

## Start here

**Status — paused after the 24 December 2026 development checkpoint.** The library has 100 skills and 100 worked guides. The central open question is whether another agent can use each one to make a better engineering decision on a new problem. No release tag or independent expert approval exists. Initial version fields are metadata.

**When the user asks you to continue, improve the framework using your own independent engineering judgment.** You own the technical approach. Inspect the current project, challenge previous assumptions, identify weaknesses the previous agent missed and act on the most consequential one you can verify. You may reorder the work, devise a better method, revise the architecture, simplify or merge overlapping guidance, or replace a suggested solution. The examples and priorities below are starting points. If you choose a different direction, briefly record the evidence and the benefit you expect. You do not need approval for routine choices within the authorized scope.

Carry the selected improvement through implementation and verification. A plan alone leaves the work open. Respect the current user's scope, [engineering policy](POLICY.md), existing work and permissions. Keep speculative guidance separate until validated and reviewed. If you cannot finish one part, preserve the evidence, state the blocker and advance another authorized part where possible.

### Recommended first improvement

**Start by testing the decision quality of [networking-transport](skills/networking-transport/SKILL.md) and its [worked guide](skills/networking-transport/references/guide.md).** It is one of six skills whose final author review was interrupted. The existing guide already covers split and combined reads. Look for a decision a new reader still cannot make, such as how to bound memory when many connections stall at once.

1. Check the current branch, working tree and [baseline commands](#resume-checks). Read [ENGINEERING.md](ENGINEERING.md). Load only the relevant skill and its dependencies. From the checkout run the following.

   ```sh
   git status --short --branch
   python -m ei route "TCP socket drops the second frame" --json
   python -m ei load --deep networking-transport
   ```

2. Confirm that the query selects `networking-transport`. Give the current guidance a fresh case. Write down what it lets a reader decide, what remains ambiguous and what observation would settle it. A routing failure belongs in the triggers or loader. A correct route followed by an unclear decision belongs in the skill or guide.
3. Reproduce the gap with a small example or deterministic test. Compare the current and proposed guidance on the same example and one unseen variation. Improve the smallest responsible part. If the example reveals no material gap, retain the useful guidance and select a stronger case or another skill.
4. Leave a reviewable change with a before/after example, verification evidence and remaining uncertainty. Use the [completion checks](#before-handing-off). Structural validation alone cannot establish that another agent made a better decision.

The other five unfinished reviews are independent. Pick by impact and available evidence. These are example questions to investigate, not confirmed defects.

| Skill | Decision to stress-test |
| --- | --- |
| [software-cpp](skills/software-cpp/SKILL.md) | What still owns the resource when construction fails midway, and what observable guarantee survives? |
| [software-rust](skills/software-rust/SKILL.md) | When is a borrowed view sufficient, and when does a caller need ownership across a deferred operation? |
| [software-compilers](skills/software-compilers/SKILL.md) | What is the earliest intermediate representation that disagrees with the source program's semantics? |
| [data-pipelines](skills/data-pipelines/SKILL.md) | How do you reconcile a restart after publishing output but before saving the checkpoint? |
| [systems-embedded](skills/systems-embedded/SKILL.md) | What happens to buffer ownership and the deadline when a second interrupt arrives during processing? |

### How to write an expert skill

Write for a capable engineer facing an unfamiliar project. Make the decision process reproducible through observable evidence, alternatives, concise rationale and tests. Keep private reasoning private. Use your own methods and vocabulary when they express the domain more accurately. The following questions are a quality check, not a required heading structure.

| What the reader needs | What to write |
| --- | --- |
| Where should I start? | Name the first artifact, caller, trace, input or measurement to inspect. Explain which uncertainty it resolves and what outcome must be preserved. |
| What could explain this? | Separate known facts from assumptions. Give plausible competing explanations, their different predictions and a low-cost check that distinguishes them. |
| Which approach fits? | Compare credible choices on the same constraints, including the simplest viable option. Name the deciding factor, costs, failure modes and the condition that would reverse the choice. |
| How should I implement it? | Identify the owner of the invariant, the smallest reversible change, the order of operations and a checkpoint before the next risky step. |
| How would I notice a mistake? | Show a plausible wrong solution that passes a shallow check. Give a counterexample, expected and observed signals, a recovery action and a regression check. |
| When is it good enough? | Define a measurable acceptance condition, adjacent behavior to preserve and limits on what the evidence proves. Label illustrative numbers and untested assumptions. |

Keep the decision procedure in `SKILL.md`. Put detailed examples, calculations, alternate branches and version-specific primary sources in `references/guide.md`. Preserve the frontmatter format and declare only necessary dependencies. Write precise actions in plain language. Replace phrases like “optimize memory” with a measurement, a decision and a check. Avoid duplicating global policy, padding every skill with the same checklist or loading the entire library. Prefer a shorter method when it supports the same sound decision.

**Example of the expected depth.** Suppose 100 connections each allow 32 queued payloads of 64 KiB. Payloads alone can occupy 200 MiB. Under a hypothetical 64 MiB process budget, a per-connection cap cannot guarantee safety. Measure queued bytes separately from parser buffers and allocator overhead. For a pausable source, compare a shared byte budget with per-connection fairness limits. If the source cannot pause, specify bounded admission or rejection and its delivery consequences. Stall consumers, fill several queues together, cancel one connection and then drain the others. Verify that credits return exactly once, memory stays within the chosen bound and unrelated consumers keep progressing. If bytes remain charged after cancellation, trace ownership from reservation to cleanup before increasing any limit.

This example illustrates how a constraint changes a decision. It is a proposed exercise, not a measured result. Adapt the method to the field. For UI work use a real interaction and observable user outcome. For rendering compare completed frames and visual correctness. For migrations compare durable state across interruption and replay.

### Before handing off

- For a changed skill, test a realistic matching request, a misleading near-match and a cross-domain request. Check the loaded content, dependencies and byte budget. Add regression coverage where it can detect the failure. Keep benchmark answers out of skill content.
- Regenerate `catalog.json` with `python -m ei index` after approved skill changes. Run the [resume checks](#resume-checks), inspect `git diff --check` and review the actual diff. For documentation-only changes, verify the instructions, links and named paths. Report skipped checks and failures.
- Update **Start here** with the current status, the highest-value next action and its success condition. Preserve the dated baseline below. Record what changed, why, files touched, exact checks and outcomes, remaining risks and any review still needed. Update counts and the inventory if the tree changes.
- Leave enough evidence for a different agent to challenge your choice and continue without the original conversation. Never promote a model-generated proposal solely because its author considers it an improvement.

## Baseline on 24 December 2026

## Delivered

- **100 skills and 100 distinct worked guides** across 20 domains. The catalog records 1,110 trigger entries and 9 explicit dependency edges. Trigger counts include terms shared by different skills. See the [complete file inventory](docs/files.md).
- **Portable core** in [ENGINEERING.md](ENGINEERING.md), [POLICY.md](POLICY.md), [AGENTS.md](AGENTS.md), [catalog.json](catalog.json) and [ei/](ei/). Each SKILL.md has a purpose, domain, triggers, requirements, version and review date. Procedures cover evidence, choices, trade-offs, verification and recovery. Deeper examples live in references/guide.md.
- **Selective loading** uses deterministic phrase matching, domain filtering, explicit overrides, recursive dependency ordering, deduplication and fallback framing. A normal load includes policy and up to three automatic roots within 8,500 UTF-8 bytes. References require explicit deep loading. The JSON route reports matches, deferred items and suggested context additions and releases. The host controls actual context removal. Keyword routing can miss intent or include incidental details.
- **Installation** uses Python 3.10+ with no third-party runtime dependency. Project-local setup supports preview, verification, conflict fallback, rollback and removal with the original checkout. Nine choices cover seven named harnesses, generic AGENTS.md and manual use. See [integration details and sources](docs/integrations.md).
- **Benchmark infrastructure** includes eight tasks, starter fixtures, reference implementations, executable checks, randomized paired assignment, human review rubric and comparative reporting. It covers architecture, debugging, Android, UI, game timing, secure logging, performance and maintenance. See the [protocol and metrics](benchmarks/README.md).
- **Initial quality controls** include metadata validation, dependency and cycle checks, catalog drift detection, a date-based review audit, automated tests and MIT licensing. The audit flags age and cannot establish that advice is current.

## Skill counts

| Domain | Skills | Domain | Skills |
| --- | ---: | --- | ---: |
| Agents | 6 | AI | 2 |
| Architecture | 3 | Backend | 3 |
| Data | 4 | Debugging | 3 |
| Design | 8 | Distributed systems | 2 |
| Frontend | 4 | Game development | 16 |
| Mobile | 8 | Networking | 1 |
| Operations | 5 | Performance | 2 |
| Reasoning | 5 | Repository engineering | 7 |
| Security | 4 | Software | 8 |
| Systems | 5 | Testing | 4 |

## Verified before the checkpoint

On Windows with Python 3.12.14 and JDK 17, the catalog validated and **32 tests passed with zero skips or failures** in 27.830 seconds. This included 14 routing and catalog tests, 12 installer tests and 6 benchmark tests. Each skill resolved by ID and rendered with its guide within the default budget. The suite checks selective file reads, ambiguous terms, bounded loading, installation and removal, existing configuration preservation and errors.

The seeded benchmark fixtures passed eight preservation checks and failed the intended 16 change checks. The reference solutions passed all 24. These results establish that the probes distinguish the supplied examples. They provide no estimate of agent improvement. A paired debugging trial stopped before both arms completed when delegated execution hit a usage limit. Incomplete trial data remains local under ignored .ei-local/ and must be excluded from comparisons.

Codex CLI prompt rendering and Gemini CLI Core instruction discovery were checked offline using disposable projects. OpenCode discovery was inconclusive. Claude Code, Cursor, Cline and OpenCode have file-level checks. Aider has an explicit launch path. No live host compliance, device lifecycle, visual accessibility or GPU performance results are claimed.

## Open work beyond the first review

Use this backlog to identify opportunities. Reprioritize it when evidence, dependencies or the user's goals change.

1. Reproduce validation, tests and a separate project install from a fresh clone. Add Windows, Linux and macOS CI across supported Python versions. Confirm safe removal on each OS.
2. Finish the improvement workflow for collecting sanitized failures, grouping repeated mistakes, recording reproducers, proposing changes and evaluating evidence. Add explicit expert review and promotion controls, version history and a changelog. Keep unreviewed suggestions outside the core.
3. Review each methodology for technical accuracy and depth. Check alternatives, decision criteria, counterexamples and recovery against primary sources and real engineering work. The last six additions covering C++, Rust, compilers, data pipelines, embedded systems and networking passed structural tests but their final author review was interrupted. Extend routing evaluation to unseen tasks, synonyms and negative examples.
4. Exercise each named harness in a real session and verify activation, conflict handling, small-context behavior, additional discovery and removal. Confirm manual paths where a host cannot execute tools. Keep the evidence matrix current.
5. Start fresh independent baseline and framework trials for all eight exercises under matched conditions. Record actual token use where available, loader overhead, correctness, performance, regressions and blinded review scores. Report sample counts and uncertainty. Include device and browser checks where required.
6. Complete contribution guidance, release and upgrade documentation, practical integration examples and a final clean-clone audit. Release only after reviewing the evidence.

## Resume checks

```sh
python -m ei validate
python -m ei list
python -m ei route "debug a race condition" --json
python -m unittest discover -s tests -v
```

Use the same checkout revision for removal of any project installation. No background task or automatic publishing is required to resume.
