# A conflict hidden by a passing local test

A contributor has staged a parser change and is editing a test locally. Your task is to backport a small compatibility fix. The original patch also touches the parser. A direct commit would include unrelated staged work. A test in this checkout could pass because of the contributor's unfinished edits.

Record the requested release commit and inspect the backport's original parent. Determine which semantics the release branch lacks. For an independent fix, create an isolated worktree from the approved release base on a fresh branch. Leave the original checkout and its index alone. If the patch depends on an unpublished API, decide whether to adapt it or obtain authorization for that prerequisite.

In a conflict, compare three meanings. The base accepted only text. The release branch added a size guard. The incoming patch accepts bytes too. Preserve the guard across both input types, define whether the bound applies before decoding and add a test at the exact limit. A mechanical choice of one side loses behavior.

Review the branch diff against the release base, including generated files and lockfile changes. Run the release branch's own tools on the isolated commit. Compare the original working state against your initial inventory. If checks now fail only in isolation, identify the missing dependency explicitly. Never import the contributor's other work to make the backport pass.
