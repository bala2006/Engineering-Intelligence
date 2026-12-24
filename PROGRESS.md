# Progress on 24 December 2026

**Paused at the user's request.** This is a development checkpoint on main. No release tag has been issued. The version fields in the code and skills are initial metadata. No expert approval or production readiness is implied.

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

## Remaining work in recommended order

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
