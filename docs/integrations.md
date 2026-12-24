# Project adapters

Only the master is an entrypoint. Keep the internal specialists outside native skill discovery directories. Activation is an instruction to the host and depends on its settings and permissions.

| --harness | Project integration |
| --- | --- |
| codex, opencode, agents | AGENTS.md |
| claude | CLAUDE.md |
| gemini | GEMINI.md |
| cursor | .cursor/rules/engineering-intelligence.mdc with alwaysApply |
| cline | .clinerules/engineering-intelligence.md |
| aider | Start with `aider --read .engineering-intelligence/ENGINEERING.md` |
| manual | Ask the agent to read .engineering-intelligence/ENGINEERING.md and follow the links |

Auto uses unambiguous Codex or Gemini session hints first, then known project markers. Otherwise choose manual. Existing conflicting instructions stay untouched. For a new host inspect its project instructions feature, choose agents only when AGENTS.md is supported, or activate manually. With no shell, read files selectively per the master.

For MCP, configure the host's stdio launcher with the absolute path to the trusted installed bin/ei (ei.exe on Windows) and a single argument `mcp`. No shell quoting or server port is needed. Nothing writes global configuration. Initialize, send notifications/initialized and request tools/list. Call ei_master first and then ei_shortlist, ei_stats, ei_discover, ei_search, ei_metadata, ei_resolve, ei_get, ei_references or ei_validate. For ei_shortlist pass a query string with several decision terms. To continue pass the numeric next cursor as start. Use arrays for ids and active. For example `{"name":"ei_get","arguments":{"ids":["debugging-races"],"active":["debugging-root-cause"]}}`. Registry JSON is returned as text. The bridge targets the [2025-06-18 lifecycle](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle) and [tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools).

Verify with a fresh session by asking the host which instruction source it read and watching a real discovery and get call. Adapter file tests alone establish installation, verification and removal. See [evidence](results.md) for live coverage.
