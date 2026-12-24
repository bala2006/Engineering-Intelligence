---
name: backend-http
description: "Use when designing HTTP endpoints, REST contracts, conditional requests, pagination or compatibility policies."
metadata:
  domain: "backend"
  triggers: "http|rest|restful|api design|apis|endpoints|pagination|etag|status codes|web api|api endpoint|http endpoint|rest endpoint|graphql api"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Define an API that survives retries and version skew

1. Trace an existing consumer through transport, validation, authorization, business logic and serialization. Identify resource identity, the mutation point, retry semantics and which errors callers can actually recover from.
2. Compare resource replacement, partial update and explicit commands. Specify omitted versus null fields, preconditions, response after a lost acknowledgment and whether repeated requests preserve the intended effect.
3. Write examples for current, older and future clients. Specify stable error identifiers, safe diagnostics, ordering and maximum page size. Check cache scope, freshness and conditional requests against [HTTP semantics](https://www.rfc-editor.org/rfc/rfc9110.html).
4. Exercise the contract over the wire with independent clients. Include concurrent modification, missing data, an interrupted response and an unknown optional field. When compatibility breaks, stage reader support before writing the new representation.

[Worked decision and verification](references/guide.md)
