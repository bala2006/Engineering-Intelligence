---
name: security-modeling
description: "Use when threat modeling an approved design, setting trust boundaries or reviewing privacy requirements."
metadata:
  domain: "security"
  triggers: "threat model|threat modeling|trust boundary|security design|data classification|data minimization|privacy review|security architecture"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Define protections from data flow and impact

1. List assets, their permitted uses, owners and deletion requirements. Draw the intended flow from collection through storage, processing, export and backups. Label trusted actors and each change of administrative control.
2. For every boundary write a protection requirement, consequence if it is absent, existing safeguard and evidence owner. Distinguish confidentiality, integrity, availability and accountability. Prioritize by impact, exposure duration and reversibility.
3. Compare removing the data flow, narrowing the retained information and applying approved platform controls. Prefer the design with fewer sensitive copies when it meets recovery and support needs. Record assumptions about providers.
4. Translate each high-impact requirement into a design review item and a local conformance test. Record residual risk, owner and recheck date. Refresh the diagram when recipients or retention change. See the [OWASP methodology](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html).

[Worked decision and verification](references/guide.md)
