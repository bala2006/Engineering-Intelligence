# Engineering Intelligence

One [master skill](SKILL.md), [mandatory engineering gates](POLICY.md) and 101 specialist methods with worked guides across 20 domains. The agent chooses expertise. A dependency-free Rust executable indexes, searches and retrieves it offline. No Python, provider key or model server is required.

## Install from a repository URL

Give an agent this instruction, replacing PROJECT with an existing directory.

> Install Engineering Intelligence from https://github.com/bala2006/Engineering-Intelligence in PROJECT. Use feat/master-registry until merged. Inspect the revision, README and src/install.rs before building. Identify your host, preview a project-local install, preserve existing instructions, install and verify. Read the installed master and policy. Show a metadata search and one chosen skill. Report whether a fresh session picked up the instructions.

Supported deployment targets are Windows and Linux. Use Git and Rust 1.85+ with Cargo and the platform linker. The checkout builds without network dependencies. On Windows use PowerShell and append .exe to the executable path if needed. Pin a reviewed commit before deploying.

```sh
git clone --branch feat/master-registry https://github.com/bala2006/Engineering-Intelligence.git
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
./.engineering-intelligence/bin/ei registry discover --domain software --query ownership
./.engineering-intelligence/bin/ei registry get software-rust
```

## Registry contract

Each success prints one JSON object with schema 1, data, serialized data_bytes and internal elapsed_us. Failure returns nonzero and diagnostics on stderr. No partial bundles. Budget includes the envelope and final LF. Default 8500 UTF-8 bytes, hard ceiling 32768. Track cumulative context in the host, passing remaining --budget. No cross-session memory or automatic model selection.

| ei registry operation | Result |
| --- | --- |
| stats | Skill count and domain counts |
| discover or search | Same paged candidate API. Repeat --domain for alternatives, --query for required case-folded substrings across ID, domain, capability description and triggers, --tag for exact trigger tags. Default six results, --limit up to 20, --page starts at 1. Sorted by ID. |
| metadata ID ... | Canonical name/ID, description used as summary, triggers, dependencies, review, version and sizes |
| resolve ID ... | Dependency-first unique order |
| get ID ... | Verified full instruction bodies and dependencies. Repeat --active ID to omit retained bodies. |
| references ID ... | Explicit guides only. --active here means retained guides. |
| validate ID ... | Check sources and dependencies against index. Add --version X.Y.Z with one ID. |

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

JDK 11+ enables the Android benchmark controls. CI supplies JDK 17. See [inventory](docs/files.md), [review workflow](docs/review.md), [benchmark protocol](benchmarks/README.md), [measurements](docs/results.md), [handoff](PROGRESS.md) and [license](LICENSE).
