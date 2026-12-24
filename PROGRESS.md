# Engineering Intelligence

## Start here

PR #2 merged at e3c7dd8. PR #3 introduces the 1.2.0 cross-domain shortlist, shorter master, iterative dependency traversal and [field trials](docs/field.md). See [README](README.md) for installation and benchmark results, [inventory](docs/files.md) for 101 specialists, and [review workflow](docs/review.md) for approval and rollback. Windows and Linux only.

Local verification covered 71 main Rust tests and the review example test. The live selection comparison improved from 16/20 to 19/20. The missed profiling terminology now has a regression check. All three arms passed 13 code checks. The compact workflow still consumed 5.3% more input tokens than the unguided control.

## Next action

Measure native multi-turn retrieval in a single host session. Compare retention costs and selective second searches on unseen tasks with independent scoring. Check whether the extra Rust body helped replay. Preserve failure and counterexample evidence. Do not reuse these public cases as blind tests.
