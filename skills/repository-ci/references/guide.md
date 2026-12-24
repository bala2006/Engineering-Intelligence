# The build that only passes after a retry

A Linux test job fails to import generated bindings after a clean checkout. A retry passes because another job uploaded a cache during the first attempt. The compiler and source revision are identical. Investigate whether the cache is serving as an undocumented build dependency.

Inspect the graph of producers and consumers. Determine which step actually generates bindings, where the output is written, which matrix variables influence it and how downstream jobs receive it. Compare the failing job's restored file list against a passing run. Avoid logging configuration values or credentials.

Reproduce with an empty cache in an isolated directory. If bindings are missing, explicitly generate them in the consuming job or publish a required build artifact from a declared prerequisite. Prefer regeneration for cheap deterministic tasks. Prefer a versioned artifact when multiple expensive consumers must use identical bytes. Include source revision, platform and generator identity in the handoff.

If the empty-cache run succeeds and a warm run fails, check whether stale outputs survive toolchain changes. Separate reusable dependency downloads from generated binaries and include the relevant lockfile and platform in the cache key.

Run both paths again. Simulate a missing required artifact and verify a clear failure before tests start. Review the final run graph to confirm no matrix branch bypasses generation and no reordered job silently consumes output from another revision.
