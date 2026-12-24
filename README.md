# Engineering Intelligence

**Development checkpoint · work paused** | [Progress, evidence and remaining work](PROGRESS.md) | [Full file inventory](docs/files.md) | [MIT](LICENSE)

Portable engineering methods for coding agents. The library contains 100 skills across 20 domains. Each pairs a compact decision procedure with a worked reference. The offline Python loader selects relevant instructions and dependencies under a byte budget.

## Try it from this checkout

Use Python 3.10+ with the standard library. Substitute an approved interpreter such as `python3` or `py -3` if needed.

```sh
python -m ei validate
python -m ei route "debug a race condition" --json
python -m ei load "debug a race condition"
python -m ei load --deep debugging-races
```

## Install in a project

Give an agent with authorized private repository access this request.

> Inspect https://github.com/bala2006/Engineering-Intelligence and install Engineering Intelligence for this project only. Identify your harness, preview the install, preserve all existing configuration, verify selection and use the master entrypoint. If automatic integration is unavailable, use the manual instructions.

See [setup, verification and removal](docs/integrations.md), [master entrypoint](ENGINEERING.md), [mandatory policy](POLICY.md) and [benchmarks](benchmarks/README.md). The checkpoint has no production release or measured agent improvement claim.
