---
name: software-typescript
description: "Use when handling TypeScript, JavaScript interoperability, API responses, narrowing and frontend library boundaries."
metadata:
  domain: "software"
  triggers: "typescript|javascript|tsconfig|discriminated union|type narrowing|node.js|runtime validation|type guard"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Keep runtime data aligned with TypeScript models

1. Inspect the effective compiler options, module target, bundler and emitted runtime. Identify untyped seams such as parsed JSON, browser storage, plugins and older JavaScript callers. Static annotations do not validate values crossing those seams.
2. Decode unknown values using explicit guards or an existing schema library. Decide how to handle excess properties, unsupported variants, absent fields and null. Preserve a useful path to invalid data without logging sensitive values.
3. Use a discriminated union for states with different legal operations. Derive shared types from a single authoritative definition where practical. Prefer concrete branches when a generic obscures the runtime invariant.
4. Check both type errors and emitted behavior in supported runtimes. Exercise older payloads, malformed nested values and a future variant. If a cast is needed, locate the missing proof and move it to the narrowest validated boundary.

[Worked decision and verification](references/guide.md)
