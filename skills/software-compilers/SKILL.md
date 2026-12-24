---
name: software-compilers
description: "Specify parsing, semantic analysis and code generation. Use when extending a language, implementing a compiler or tracing incorrect generated behavior across intermediate representations."
metadata:
  domain: "software"
  triggers: "compiler design|compiler frontend|code generation|codegen|language parser|parsing|lexer|tokenizer|abstract syntax tree|parser|operator precedence|intermediate representation|llvm ir|compiler optimization|compilers"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Verify the contract between compiler stages

1. Specify accepted syntax and observable behavior independently. Include precedence, associativity, scope, evaluation order, side effects, type conversions and invalid programs. Start with a minimal source example and its expected value, effects or diagnostic span.
2. Capture tokens with source ranges and compare the parsed tree with the intended grouping. For small expression grammars, compare recursive descent plus precedence handling with a generated parser for an existing formal grammar. Require progress or termination during error recovery.
3. Resolve names and types before lowering. Preserve source origins so diagnostics can identify the user's expression. Keep invalid nodes from silently becoming executable defaults.
4. Inspect control-flow edges, value definitions, conversions and side effects in the intermediate representation. Run the backend verifier where available. Compare an independent reference evaluation with unoptimized and optimized outputs under the same defined semantics.
5. Locate the earliest divergent stage. Reduce the failing program while preserving that discrepancy. Add a positive example, a nearby rejected case and a runtime test that observes effects as well as the returned result.

When a value is correct but effects differ, compare traces at consecutive pass boundaries. A structurally valid intermediate representation can still execute the wrong path.

[Worked example and verification](references/guide.md)
