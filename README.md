# Engineering Intelligence

One [master skill](SKILL.md), [mandatory engineering gates](POLICY.md) and 101 specialist methods with worked guides across 20 domains. The agent chooses expertise. A dependency-free Rust executable indexes, searches and retrieves it offline. No Python, provider key or model server is required.

## Install with your coding agent

Open your project on Windows or Linux and paste this prompt into an agent with terminal, network and file access.

```text
Install Engineering Intelligence in my current project and use it now.
1. Record the absolute project root and identify your coding harness. Clone https://github.com/bala2006/Engineering-Intelligence.git into a separate persistent tools directory outside the project. Reuse a matching clean checkout if available. Preserve existing files and settings.
2. Read README.md and src/install.rs. Check Git, Rust 1.85+, Cargo and the native linker. If missing, use the host's approved setup method or tell me exactly what is blocked.
3. From the tools checkout run cargo build --release --locked --offline. Use ./target/release/ei (.exe on Windows) to run validate, then install --target "<absolute project root>" --harness <host> --dry-run. Use the README adapter name or auto. If safe, repeat without --dry-run, then run verify --target "<absolute project root>". Keep this checkout for rollback.
4. Return to the project. Read .engineering-intelligence/ENGINEERING.md, POLICY.md and SKILL.md inside that directory. Run the installed .engineering-intelligence/bin/ei master and registry shortlist --query "dependency graph cycles". Inspect the descriptions and fetch a matching ID with registry get. Verify its dependencies.
5. Follow the master on engineering tasks. If automatic activation is unavailable, use the master manually now and explain how to activate it next session. Report the installed path, revision, adapter and checks. Never claim a step succeeded without verifying it.
```

[Manual setup](#manual-setup) · [Host adapters](docs/integrations.md) · [Removal](#removal-and-rollback)

## Benchmarks

**The agent chose the expected specialist on 19 of 20 issues**, up from 16. Searching across domains helped it find expertise outside its first guess.

![The expected specialist appeared first on 80% of issues, up from 25%. Correct AI choices rose from 80% to 95%.](docs/selection.svg)

| Measure | v1.1 | v1.2 | Change |
| --- | ---: | ---: | ---: |
| Correct AI choice across 20 issues | 80% | 95% | +15 percentage points |
| Candidate metadata | 20,782 B | 11,915 B | −42.7% |
| Prompt bytes across two coding tasks | 48,421 | 38,710 | −20.1% |
| Total model input tokens | 106,638 | 104,507 | −2.0% |
| Code checks passed | 13/13 | 13/13 | Unchanged |

The same Codex model repaired a dependency planner and an offline edit queue. Without EI it also passed 13/13 checks using 99,243 input tokens. **v1.2 used 5.3% more tokens than the unguided run.** These two tasks do not establish a general coding quality gain.

### Skill retrieval speed

Median time per command including CLI startup. Each cell uses 50 runs of the actual queries or skill bundles from those repairs on [GitHub Actions](https://github.com/bala2006/Engineering-Intelligence/actions/runs/51627388981). Model response time is excluded.

| Task | Linux search | Linux load | Windows search | Windows load |
| --- | ---: | ---: | ---: | ---: |
| Build graph · 2 skills | 2.26 ms | 1.80 ms | 7.65 ms | 7.15 ms |
| Offline replay · 3 skills | 2.24 ms | 1.85 ms | 7.57 ms | 7.32 ms |

[How we measured it and how to rerun](docs/field.md)

## Manual setup

Supported deployment targets are Windows and Linux. Use Git and Rust 1.85+ with Cargo and the platform linker. The checkout builds without network dependencies. On Windows use PowerShell and append .exe to the executable path if needed. Pin a reviewed commit before deploying.

```sh
git clone https://github.com/bala2006/Engineering-Intelligence.git
cd Engineering-Intelligence
cargo build --locked --offline --release
./target/release/ei validate
./target/release/ei install --target "../PROJECT" --harness auto --dry-run
./target/release/ei install --target "../PROJECT" --harness auto
./target/release/ei verify --target "../PROJECT"
```

When you know the host, substitute its [adapter name](docs/integrations.md) for auto on both calls. The installer writes a hidden runtime with a native binary and one pointer when safe. Unknown or ambiguous detection and instruction conflicts fall back to manual activation. Review runtime provenance before running it. Use a native build per OS and architecture. Keep the exact checkout and binary for removal.

From the project root read .engineering-intelligence/ENGINEERING.md, POLICY.md and SKILL.md in that directory. For example, when investigating a retained borrow, inspect descriptions before choosing software-rust.

```sh
./.engineering-intelligence/bin/ei registry stats
./.engineering-intelligence/bin/ei registry shortlist --query "ownership rust borrow"
./.engineering-intelligence/bin/ei registry get software-rust
```

## Registry contract

Each success prints one JSON object with schema 1, data, serialized data_bytes and internal elapsed_us. Failure returns nonzero and diagnostics on stderr. No partial bundles. Budget includes the envelope and final LF. Default 8500 UTF-8 bytes, hard ceiling 32768. Track cumulative context in the host, passing remaining --budget. No cross-session memory or automatic model selection.

| ei registry operation | Result |
| --- | --- |
| shortlist | Pass --query "terms" across domains. Returns an ID-to-description map with required IDs and a next cursor. Repeat --active ID to omit retained bodies. Use --start N for continuation. Default four rows, --limit up to 12. |
| stats | Skill count and domain counts |
| discover or search | Same paged candidate API. Repeat --domain for alternatives, --query for required case-folded substrings across ID, domain, capability description and triggers, --tag for exact trigger tags. Default six results, --limit up to 20, --page starts at 1. Sorted by ID. |
| metadata ID ... | Canonical name/ID, description used as summary, triggers, dependencies, review, version and sizes |
| resolve ID ... | Dependency-first unique order |
| get ID ... | Verified full instruction bodies and dependencies. Repeat --active ID to omit retained bodies. |
| references ID ... | Explicit guides only. --active here means retained guides. |
| validate ID ... | Check sources and dependencies against index. Add --version X.Y.Z with one ID. |

For selection, start with a few specific terms describing the engineering decision. The shortlist matches distinct words from names, triggers and descriptions. Rarer words count more. Ranking is deterministic and never retrieves bodies. Use the same terms and active set across pages. A narrow byte budget can shorten a page. If a page cannot hold the next complete item the command fails explicitly. Use exact search for mandatory filters.

Use up to ten explicit IDs. Empty matches are valid. Broaden terms or inspect another domain before selecting. The level-one catalog is internal. Never paste it into the model. `ei mcp` exposes the same read-only operations over stdio. Legacy list, route, load, audit and bench remain available for compatibility and controlled comparisons. Task-based routing is a lexical baseline outside the master workflow.

## Removal and rollback

From the retained checkout run `./target/release/ei uninstall --target "../PROJECT" --dry-run`, then repeat without --dry-run. Back up local edits before removal. Changed or foreign content can block cleanup. For upgrades remove the old version with its own checkout first. Install and verify the new version. Restore the previous pair the same way if verification fails. For legacy installations retain their original uninstaller until migrated. No system configuration is changed.

## Verify and contribute

```sh
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo run --offline -- validate
cargo run --release --offline --example discovery
```

JDK 11+ enables the Android benchmark controls. CI supplies JDK 17. See [inventory](docs/files.md), [review workflow](docs/review.md), [benchmark protocol](benchmarks/README.md), [field benchmarks](docs/field.md), [earlier measurements](docs/results.md), [handoff](PROGRESS.md) and [license](LICENSE).
