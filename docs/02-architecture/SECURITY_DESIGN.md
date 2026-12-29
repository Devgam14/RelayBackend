# Security design

- **API keys:** generate high-entropy random secrets; display once, store a slow/appropriate one-way hash (with key identifier/prefix for lookup), compare safely, support revocation/rotation, and never log raw values. Authentication is not implemented yet.
- **Secret storage:** signing secrets and credentials require a documented encryption/key-management approach before production; environment files are local-only and must not be committed.
- **Validation:** cap request body size, require expected content types, validate event types/JSON shape, and reject malformed input with safe errors.
- **Organization isolation:** derive tenant from authenticated credential, never trust body organization IDs; scope every query and mutation, and test cross-tenant denial.
- **Webhook signatures:** planned HMAC over a precisely defined timestamp and raw body, with versioning and constant-time verification guidance. Never confuse signature verification with encryption; use HTTPS.
- **HTTPS:** require HTTPS for public destination endpoints in production. TLS termination and certificate validation must be configured; do not send secrets over plaintext.
- **Rate limits:** implement bounded per-key/tenant ingestion and delivery concurrency before broad public availability. Policy and storage mechanism remain undecided.
- **Sensitive data:** event payloads may contain personal or financial data. Minimize access, define retention/deletion, restrict logs, and avoid storing destination response bodies without need.
- **Safe logging:** log request/event/delivery identifiers and error classes; redact auth headers, secrets, full payloads, and sensitive query parameters.
- **SSRF protection:** destination URLs are untrusted. Validate scheme and DNS/IP results; block loopback, private, link-local, multicast, reserved, and cloud metadata ranges; account for DNS rebinding and redirects; revalidate resolved addresses at connection time or use a hardened egress policy. Restrict ports as appropriate. Do not assume URL parsing alone is sufficient. This requires careful implementation and security tests before enabling arbitrary destinations.

Stage 01 exposes only a loopback-bound health endpoint by default and has no authentication or outbound requests. It is not a production security boundary.
