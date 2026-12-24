---
name: repository-orientation
description: "Locate the effective implementation, source of truth and verification path in an unfamiliar repository. Use before editing unknown code or mapping a monorepo."
metadata:
  domain: "repository"
  triggers: "repo analysis|repository analysis|understand the codebase|unfamiliar codebase|onboard|monorepo|map the repo|codebase overview|explore the repository|where is this implemented|codebase analysis|explore this repo|unfamiliar repository"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Find the running code

1. Establish the checkout root, current revision, active configuration and local changes. Read relevant instructions from the root through the target subtree. Inspect build manifests, lockfiles, task definitions and the CI job that exercises this path before running unfamiliar tooling.
2. Start at an observable boundary such as a command, route, event or serialized field. Trace through registration and injection to the concrete implementation and the state it changes. Check flags, platform selectors and generated inputs. Distinguish tracked sources from copied build products.
3. Trace backward from one existing test or runtime observation. If the paths disagree, explain why before patching. Prefer a focused probe that reveals the selected implementation without changing the repository.
4. Record the owning package, public contract, downstream readers, regeneration command if needed, smallest failing check and adjacent regression check. Expand the map only across boundaries that change a decision.

[Worked investigation and handoff](references/guide.md)
