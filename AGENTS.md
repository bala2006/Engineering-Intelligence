# Working in this repository

For work on the framework itself, start with the [active handoff in PROGRESS.md](PROGRESS.md#start-here). When asked to continue, use your own engineering judgment to choose, implement and verify the most valuable improvement within scope. Update the handoff with the evidence and next action. Reading the repository alone does not authorize changes.

Read [ENGINEERING.md](ENGINEERING.md) and follow [POLICY.md](POLICY.md). For setup in another project follow [README.md](README.md) and inspect install.py first. The checkout itself is already usable.

Use Python 3.10+ and the standard library. After approved skill changes run `python -m ei index`, `python -m ei validate` and `python -m unittest discover -s tests`. Keep generated catalog changes with the sources. Never import a proposal as trusted guidance without review.
