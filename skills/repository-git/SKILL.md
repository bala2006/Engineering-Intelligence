---
name: repository-git
description: "Keep Git history and working changes intact while preparing commits, branches, conflict resolutions and reversions."
metadata:
  domain: "repository"
  triggers: "git|merge conflict|cherry pick|rebase|revert commit|worktree|staged changes|branch cleanup|commit changes|push branch"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Preserve the index, working tree and history

1. Identify the repository, current branch or detached revision, upstream and operation in progress. Inspect staged, unstaged and untracked paths separately. Keep a private list of preexisting changes. A clean tracked diff says nothing about untracked files.
2. Establish the requested unit of change and the intended destination. If ownership overlaps a staged file, isolate your work in a separate authorized checkout or select reviewed hunks. Avoid broad staging, automatic stashes and branch switches that move unrelated work.
3. Resolve conflicts from base, both intentions and the new behavioral contract. Regenerate derived outputs from resolved inputs. For shared history prefer a reviewed compensating commit. Require explicit scope for destructive history changes.
4. Inspect the exact proposed commit with `git diff --cached` and `git diff --cached --check`. Verify its behavior independently of unstaged edits. Compare the resulting commit, working tree and requested remote reference after any authorized publication.

[Conflict resolution with mixed ownership](references/guide.md)
