# Working in this repository

Start with [the active handoff](PROGRESS.md#start-here). Read [ENGINEERING.md](ENGINEERING.md) and apply [POLICY.md](POLICY.md). Use the one master [SKILL.md](SKILL.md). Reading guidance alone does not authorize edits.

For project installation inspect src/install.rs and follow README.md. Keep Rust as the sole runtime. After approved skill edits bump each affected version, run cargo run --offline -- index and commit catalog.json with the source. Run cargo fmt --all -- --check, cargo clippy --offline --all-targets -- -D warnings, cargo run --offline -- validate and cargo test --offline. Never import a proposal as trusted guidance without review. Preserve evidence and update the handoff when continuing framework work.
