---
name: security-logging
description: "Use when implementing secure logging, privacy-preserving telemetry, audit records or redaction."
metadata:
  domain: "security"
  triggers: "secure logging|logging|redaction|log sink|privacy|pii|sensitive data|audit logs|telemetry schema|redact"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Limit diagnostic data at the point of creation

1. Identify the operational question and authorized audience for each event. Trace collection, enrichment, formatting, forwarding, retention and deletion. Start with synthetic records. Document the minimum fields and allowed values.
2. Build a fresh event from explicitly approved fields. Enforce primitive types, finite ranges and bounded enums. Omit optional malformed values and specify a safe representation for missing required categories. Keep raw objects and exception messages out of the event.
3. Prefer stable reason codes over free text. Separate compliance records from debugging signals when their readers or retention differ. Consider whether combinations of individually innocuous fields identify a person.
4. Verify the final emitted bytes, including fallback logging paths and automatic enrichers. Exercise a missing sink, invalid record and full queue. Consult [OWASP logging guidance](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) alongside the project's retention policy.

[Worked decision and verification](references/guide.md)
