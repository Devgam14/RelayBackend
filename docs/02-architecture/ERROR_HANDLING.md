# Error handling

At the HTTP boundary, distinguish invalid client input, authentication/authorization failures, missing tenant-scoped resources, conflicts, rate limits, dependency unavailability, and unexpected faults. Map them to stable status/code responses without returning internal exception text, SQL, stack traces, or secrets. Log internal causes at appropriate severity with correlation context.

In Rust, return `Result` for fallible operations, use `?` to preserve propagation, and convert errors at a deliberate boundary. Avoid panics for malformed configuration or runtime requests. Fail fast at startup for invalid required configuration or an unusable listener. For Stage 01, configuration and bind failures terminate startup; health returns a static successful JSON response. A shared error response type should be added when routes need it, not built speculatively.

## Unavailable-database policy
- **Startup:** fail fast. The process connects to PostgreSQL (bounded pool and acquire timeout) and runs pending SQLx migrations before binding the HTTP listener. If the database is unreachable or migrations fail, startup logs/propagates an error without exposing credentials and exits non-zero.
- **Runtime:** degrade readiness, keep liveness up. `GET /health` checks process liveness only and continues returning `200 OK` (`{"status":"ok"}`). `GET /ready` runs `SELECT 1` against the pool and returns `503 Service Unavailable` (`{"status":"not_ready","checks":{"database":"unavailable"}}`) when the database cannot be reached. Internal error details stay in logs and are never returned in the HTTP response body.
