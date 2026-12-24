# Project integrations

## Installing from a repository URL

Give the agent the repository URL and this request.

> Install Engineering Intelligence for this project only. Inspect the source, setup instructions, target rules and your harness first. Use the narrowest compatible adapter and preview it. Preserve existing configuration and ask before editing any of it. Verify installation and skill selection, then use the entrypoint for this task. If tools are unavailable, use the manual path and say what remains unverified.

1. Identify the intended **project root**, environment, permitted tools and interpreter. Inspect the repository at a reviewed revision in a separate directory. Keep that checkout to verify or remove the installation. Avoid running a script directly from a remote URL.
2. Run the following from the checkout. Replace `PROJECT` with an existing project path in quotes. Use `python3` on macOS or Linux, `py -3` on Windows, or an approved interpreter with Python 3.10+. The commands use the standard library and local files.
3. If the harness is known, replace `auto` with its name in **both** install commands. Check the preview before proceeding. Existing rules take precedence. A fallback to `manual` means the runtime is available but the project has no automated pointer.

```sh
python install.py install --target "PROJECT" --harness auto --dry-run
python install.py install --target "PROJECT" --harness auto
python install.py verify --target "PROJECT"
```

The automatic selection treats the presence of a Codex thread ID and [Gemini shell mode](https://geminicli.com/docs/reference/commands/) as session hints. Otherwise it checks top-level configuration names such as `.opencode`, `.cursor` and `.aider.conf.yml`. Hints can be inherited or stale. Multiple matches or no match select manual activation. The installer never installs an agent or requests credentials.

## Harness matrix

The links document each host's convention. Installation uses one shared [project pointer](../adapters/project.md), with [frontmatter](../adapters/cursor.mdc) for Cursor. The table separates local tooling evidence from the remaining user-side checks.

| Adapter | Mechanism | Verification and limits |
| --- | --- | --- |
| [Codex](https://developers.openai.com/codex/guides/agents-md/) `codex` | Root `AGENTS.md` | CLI prompt rendering checked offline. Overrides and context limits can suppress guidance. |
| [OpenCode](https://opencode.ai/docs/instructions/) `opencode` | Root `AGENTS.md` | File tested. Host discovery unverified. Project config may be disabled. |
| [Claude Code](https://code.claude.com/docs/en/memory) `claude` | Root `CLAUDE.md` | File tested. Confirm the file in a fresh session's context. |
| [Cursor](https://cursor.com/docs/context/rules) `cursor` | `.cursor/rules/engineering-intelligence.mdc` | File and `alwaysApply` tested. Check the project's active rules. |
| [Cline](https://docs.cline.bot/customization/cline-rules) `cline` | `.clinerules/engineering-intelligence.md` | File tested. Confirm the rule is enabled. A legacy single-file layout needs manual activation. |
| [Aider](https://aider.chat/docs/usage/conventions.html) `aider` | `aider --read .engineering-intelligence/ENGINEERING.md` | Local runtime tested. Explicit launch needed. Supply the loader output if the session has no shell. |
| [Gemini CLI](https://geminicli.com/docs/cli/gemini-md/) `gemini` | Root `GEMINI.md` | Core memory discovery checked offline. Configurable filenames and trust still affect real sessions. |
| Other `agents` | Root `AGENTS.md` | File tested. Use only when the host documents support. |
| `manual` | Open entrypoint and policy directly | Local runtime tested. No host discovery assumed. |

The Windows offline probes used disposable projects with the real loader and a one-skill fixture. Codex CLI `0.180.0-alpha.5.1` rendered both pointers with `codex debug prompt-input`. Gemini CLI Core `0.29.0` found one project file using `getEnvironmentMemoryPaths`, `readGeminiMdFiles` and `concatenateInstructions`. Neither output included the sample skill body. These checks covered discovery only. An OpenCode configuration probe did not establish discovery. No live model compliance test was performed.

### Repeat the offline discovery checks

Use separate empty, disposable projects and a trusted local CLI. Install with the explicit harness in each. Run the checks in the target project root. Avoid sharing raw prompt dumps or local config. The following checks print only whether the expected pointers appeared without a full debug skill. They require the tested CLI features and are optional.

For Codex, give `CODEX_HOME` an empty temporary directory for this test only. Use PowerShell with a Codex version exposing `debug prompt-input`.

```powershell
$rendered = codex debug prompt-input "Show installed instructions" | Out-String
if ($LASTEXITCODE -ne 0) { throw "Codex prompt rendering failed" }
$rendered.Contains('.engineering-intelligence/ENGINEERING.md')
$rendered.Contains('.engineering-intelligence/POLICY.md')
$rendered.Contains('skills/debugging-root-cause/SKILL.md')
```

Expect `True`, `True`, `False`. For Gemini CLI, set `EI_CORE` to the absolute path of the installed `@google/gemini-cli-core` package. Run this JavaScript as a local `.mjs` file with Node from the Gemini project root. These are version-specific diagnostic imports. The adapter itself has no Node dependency.

```js
import { pathToFileURL } from 'node:url'
import { join } from 'node:path'
const path = join(process.env.EI_CORE, 'dist/src/utils/memoryDiscovery.js')
const memory = await import(pathToFileURL(path))
const paths = await memory.getEnvironmentMemoryPaths([process.cwd()])
const docs = await memory.readGeminiMdFiles(paths, false)
const rendered = memory.concatenateInstructions(docs, process.cwd())
console.log(paths.length, rendered.includes('.engineering-intelligence/ENGINEERING.md'),
            rendered.includes('.engineering-intelligence/POLICY.md'),
            rendered.includes('skills/debugging-root-cause/SKILL.md'))
```

Expect `1 true true false`. If the installed host has changed, check its current documentation and repeat discovery using its supported context inspector. A changed diagnostic interface alone does not establish whether the project pointer works.

## Activating and verifying

Run from the target project, after reviewing and trusting the installed code.

```sh
python -B .engineering-intelligence/ei route "debug a regression"
python -B .engineering-intelligence/ei load "debug a regression"
```

Expect `debugging-root-cause` and the mandatory policy in the loaded output. `verify` compares the installed files to the checkout, runs validation and tests both commands locally. Use a fresh host session to check that it found the correct pointer and can produce the same selection. Never assume an installed file forces a model to obey instructions. The [Agent Skills format](https://agentskills.io/specification) makes individual skill directories portable. Installing the complete collection into a host's auto-discovered skill roots could expose every description, so this installer keeps it in a private project subdirectory.

If an existing rule would be overwritten or shadowed, use manual activation. With the owner's permission, the project maintainer can merge the [pointer](../adapters/project.md) into their existing instructions. Such edits must be removed by the maintainer during uninstall. If Python or writes are unavailable, open [ENGINEERING.md](../ENGINEERING.md) and [POLICY.md](../POLICY.md) in the reviewed checkout, follow the manual dependency traversal there and pass the chosen excerpts to the agent. Use a selected skill's guide only for a deeper decision.

## Removing or upgrading

```sh
python install.py uninstall --target "PROJECT" --dry-run
python install.py uninstall --target "PROJECT"
```

- Use the **same reviewed checkout revision**. Before upgrading, uninstall with the original version, then install from the new one. Repeating a matching install verifies it. To change adapters, uninstall first.
- All writes are local to the target. The installer uses exclusive creation and rolls back newly created paths after installation errors. It refuses symlinks, Windows reparse points and unexpected file types in managed paths. Use a physical project path and avoid concurrent changes during setup or removal. Keep project changes under normal version control review.
- Unexpected files, locally edited content or a different checkout can block verification and removal. Compare the affected paths, preserve work elsewhere, then restore only the original managed files before retrying. Use `-B` to avoid bytecode caches. Ordinary `ei/__pycache__` entries are accepted only if the current interpreter reproduces their bytes from the verified source. Preserve other cache entries outside the runtime before retrying. On interrupted operations, inspect the resulting tree before retrying. Removal preflights changes and removes only matching managed files, verified caches and empty managed directories. Files added alongside a pointer are left alone.
- Setup does not edit global config, ignore files, package managers, hooks or credentials. Local project files can appear in Git status. Decide explicitly whether to commit them.
