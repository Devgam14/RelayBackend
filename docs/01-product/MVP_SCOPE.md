# MVP scope

## Proposed product MVP
- Organization-scoped API keys and authorization.
- Event ingestion with validation, stable IDs, and idempotency.
- PostgreSQL persistence and destination configuration.
- Asynchronous HTTP delivery, HMAC signatures, bounded retries, and attempt history.
- Health and operational diagnostics; documented deployment and security constraints.

## Current engineering increment
Only Stage 01 is implemented: a configurable Axum HTTP process and liveness endpoint. Product MVP functionality remains future work. Stage 02 must complete and be verified before event persistence or API success semantics are introduced.

## Open product choices
Retention windows, payload size limit, retry schedule, event ordering, endpoint management interface, API compatibility policy, rate limits, and availability targets remain undecided.
