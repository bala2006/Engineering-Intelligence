# When the example works only for its author

A quickstart tells readers to invoke a command from the repository root. The distributed archive has no development-only wrapper. The author also has a globally installed copy on the search path. A shell transcript from that machine cannot demonstrate that the archive works.

Start with the actual release artifact and its checksum. Extract it into a disposable path with spaces, identify the executable resolved by the example and verify its version. Use a clean environment with the documented prerequisites. Record whether installation creates files inside the example project, the user's home or a shared cache.

If the wrapper exists only in source, choose between a source-development guide and an end-user guide. Put the shipped entry point first for end users. Link contributor setup separately. Include a concrete success indicator such as the version reported by the installed command and the expected project-local configuration path.

Repeat with a preexisting configuration. If installation refuses to overwrite it, show how to inspect the conflict and choose an alternate location. Verify that the removal procedure preserves preexisting files and any edited configuration. Make a failed removal visible with a clear recovery instruction.

Retain a small fixture containing the exact example commands as an executable documentation test. On a release that changes argument parsing, package layout or supported runtimes, rerun it against the packaged files before publishing updated claims.
