---
name: security-advisories
description: "Use when auditing dependencies against known advisories, planning a vendor fix or reviewing a software bill of materials."
metadata:
  domain: "security"
  triggers: "dependency audit|dependency auditing|known vulnerability|vulnerability analysis|advisory|dependabot|cve|sbom|supply chain|security patch"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Remediate a published dependency advisory

1. Start with the publisher's advisory and affected package coordinates. Record ecosystem, vendor, affected and fixed versions, publication date and any distribution backport notice. Separate confirmed details from pending vendor guidance.
2. Compare approved inventory, resolved lockfile and shipped artifact. Trace direct and transitive ownership, build-only use and deployment versions. Treat missing inventory as unknown. A manifest range alone cannot establish the deployed revision.
3. Compare an official patched release, supported distribution backport or vendor-approved mitigation. Check compatibility and provenance. If none is available, escalate to the responsible maintainer with an owner and review deadline.
4. Use a clean build, contract tests and artifact inventory to verify remediation. Track deployment coverage and rollback risk. Preserve relevant notices and never dismiss a report merely to clear a dashboard. See [GitHub alert handling](https://docs.github.com/en/code-security/dependabot/dependabot-alerts/viewing-and-updating-dependabot-alerts).

[Worked decision and verification](references/guide.md)
