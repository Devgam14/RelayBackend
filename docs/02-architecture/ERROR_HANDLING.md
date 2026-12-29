# Error handling

At the HTTP boundary, distinguish invalid client input, authentication/authorization failures, missing tenant-scoped resources, conflicts, rate limits, dependency unavailability, and unexpected faults. Map them to stable status/code responses without returning internal exception text, SQL, stack traces, or secrets. Log internal causes at appropriate severity with correlation context.

In Rust, return `Result` for fallible operations, use `?` to preserve propagation, and convert errors at a deliberate boundary. Avoid panics for malformed configuration or runtime requests. Fail fast at startup for invalid required configuration or an unusable listener. For Stage 01, configuration and bind failures terminate startup; health returns a static successful JSON response. A shared error response type should be added when routes need it, not built speculatively.
