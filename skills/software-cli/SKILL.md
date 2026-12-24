---
name: software-cli
description: "Design command line interfaces and portable subprocess contracts. Use for exit status, shell quoting, pipes, output formats and cancellation."
metadata:
  domain: "software"
  triggers: "command line interface|CLI flags|exit code|subprocess|stdout|stderr|broken pipe|argument parser"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Treat a command as an interface

1. Inventory interactive users, scripts and supervisors. Specify argument boundaries, input encoding, working directory, environment overrides, precedence and the exact success condition.
2. Pass arguments as a vector to a trusted executable. Separate data from flags with the program's documented convention. Reject unknown options and contradictory modes before mutation.
3. Keep machine output on stdout and diagnostics on stderr. Version schemas and define status codes for usage, failed operations and successful empty results. Flush and handle a closed pipe.
4. Drain both pipes concurrently with byte limits. Give child execution and stream collection one deadline. Check whether descendants can inherit pipes and who owns cancellation and cleanup.
5. Exercise a compiled binary from an unrelated directory. Include spaces, Unicode, leading dashes, invalid options, a failing child and a stalled reader on each supported platform.

[Worked example](references/guide.md)
