# DEC-008: Network only on request

- **Status:** accepted
- **Formerly:** D-08 in `docs/decisions.md` (same number; code and docs may still cite D-08)

**Decision.** No telemetry, no automatic network access; Nexus calls happen when the user acts
(or enables *check updates at start*). The API key is stored with mode `0600` and redacted from
logs.
**Why.** Privacy and trust; Nexus' API acceptable use policy also asks clients to keep requests
low (rate limits are tracked per call).
