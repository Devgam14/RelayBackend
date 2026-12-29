# Glossary

| Term | Meaning |
|---|---|
| At-least-once | A message may be delivered more than once, but retry policy aims not to silently abandon eligible work. |
| Idempotency key | Stable caller-provided identifier used to recognize repeated submissions. |
| HMAC signature | Message authentication code computed with a shared secret so a receiver can verify payload authenticity. |
| Tenant isolation | Ensuring one organization cannot access another organization's records. |
| Backoff | Increasing delay between retries, commonly with jitter and a maximum. |
| SSRF | Server-side request forgery: abusing a server's outbound request capability to reach unintended network resources. |
| Source of truth | Durable canonical record from which work can be recovered or inspected. |
| Modular monolith | One deployable application with clearly separated internal modules and responsibilities. |
