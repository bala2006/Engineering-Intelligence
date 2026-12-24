---
name: software-python
description: "Use when implementing Python packages, iterators, context managers, async tasks or import-safe utilities."
metadata:
  domain: "software"
  triggers: "python|python packaging|generator|iterators|asyncio|context manager|virtual environment|python cli"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Build predictable Python boundaries

1. Confirm interpreter and dependency versions, execution entry point and module resolution. Reproduce from a clean working directory. Inspect side effects at import time and which objects are shared by repeated calls.
2. Mark inputs as one-shot iterables or reusable sequences. Choose streaming for early exit or bounded memory. Materialize only when multiple passes, random access or a stable snapshot justifies it.
3. Assign file handles and tasks to explicit owners. Keep cleanup in a context manager or finally path. Preserve cancellation and exception causes. Move blocking work off an event loop only after planning shutdown and bounding outstanding work.
4. Test a single-pass iterator, empty input, early failure and repeated invocation in one process. Repeat through the actual command from outside the source tree. If behavior differs, check imports, environment and encodings before changing logic.

[Worked decision and verification](references/guide.md)
