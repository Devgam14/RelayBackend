# Product vision

## Immediate MVP direction
Build a dependable, understandable modular monolith: accept authenticated organization events, persist them before acknowledging, route them to configured destinations, deliver asynchronously, and retain attempt history with safe retries. Start with PostgreSQL as the source of truth and one application deployment. Each milestone must be testable before adding another.

## Eventual platform direction
Become a trusted delivery layer for product teams: organization isolation, API key lifecycle, destination management, HMAC signatures, idempotent ingestion, delivery inspection and replay controls, rate limits, metrics, and horizontally scalable workers. Add queueing infrastructure only when measured throughput or latency needs justify the operational cost.

## Product principles
- Durability and transparent delivery state over optimistic success claims.
- At-least-once delivery with consumer-side idempotency, not impossible promises of exactly-once HTTP effects.
- Secure defaults, tenant-scoped access, and prevention of internal-network webhook abuse.
- Explicit, observable failure modes and incremental implementation.

The vision describes direction, not implemented functionality. Current shipped behavior is limited to Stage 01; see `progress/CURRENT_STATUS.md`.
