# Architecture decisions

## Rust stable
- **Context:** infrastructure service needs predictable performance and strong compile-time safety.
- **Decision:** Rust stable, edition 2024.
- **Reasoning:** memory safety and explicit error/concurrency handling suit long-lived backend services.
- **Alternatives:** Go, Java, TypeScript.
- **Trade-offs:** steeper learning curve and compile times; ecosystem is mature for async backend work.

## Tokio
- **Context:** concurrent HTTP and later background I/O.
- **Decision:** Tokio multi-thread runtime.
- **Reasoning:** established async runtime compatible with Axum and SQLx.
- **Alternatives:** synchronous server or another runtime.
- **Trade-offs:** async complexity; blocking work must not occupy executor threads.

## Axum
- **Context:** typed HTTP API needed with Tokio.
- **Decision:** Axum for routing and request/response extraction.
- **Reasoning:** integrates with Tower/Tokio and keeps handlers composable.
- **Alternatives:** Actix Web, Hyper directly.
- **Trade-offs:** extractor behavior and framework version become part of API implementation.

## PostgreSQL
- **Context:** events and delivery state must survive process failure and support transactional relationships.
- **Decision:** PostgreSQL as the first durable store in Stage 02.
- **Reasoning:** transactions, constraints, JSONB, and operational maturity fit the initial data model.
- **Alternatives:** embedded DB, external broker-first architecture.
- **Trade-offs:** database operations and migrations require operational care; not present in Stage 01.

## SQLx
- **Context:** asynchronous explicit SQL and migrations are desired.
- **Decision:** SQLx for PostgreSQL access and migrations in Stage 02.
- **Reasoning:** async pool, compile-time query options, and visible SQL.
- **Alternatives:** Diesel, ORM, handwritten driver.
- **Trade-offs:** query/build setup and database testing discipline; dependency is not yet added.

## Modular monolith
- **Context:** product is early and domain boundaries are still being learned.
- **Decision:** one deployable application with modules by responsibility.
- **Reasoning:** simple deployment and debugging while retaining code boundaries.
- **Alternatives:** microservices from inception.
- **Trade-offs:** modules require discipline; independent scaling is deferred until evidence supports it.

## No Redis in initial milestone
- **Context:** initial requirements are durable event storage and a small service, not measured high-throughput ephemeral coordination.
- **Decision:** do not add Redis for Stage 01 or initial database foundation.
- **Reasoning:** PostgreSQL should be the durable truth; fewer services simplify local development and failure modes.
- **Alternatives:** Redis queue/cache from day one.
- **Trade-offs:** later throughput/coordination may require a queue or cache; reassess in Stage 12 with measurements.

## Unavailable-database policy
- **Context:** Relay depends on PostgreSQL for durable storage and migrations, and must behave predictably both when starting up and when connectivity drops mid-run.
- **Decision:** fail fast at startup before binding the HTTP listener; at runtime, return `503 Service Unavailable` from `GET /ready` while keeping `GET /health` returning `200 OK`.
- **Reasoning:** refusing to bind against an unreachable or unmigrated database prevents serving traffic with broken persistence and lets supervisors retry cleanly. Once running, separating liveness (`/health`) from readiness (`/ready`) stops orchestrators from needlessly killing a live process during transient database blips while still pulling it out of ready rotation.
- **Alternatives:** start degraded on startup failure and poll/migrate in the background.
- **Trade-offs:** startup requires PostgreSQL to be reachable first; transient outages during startup trigger process restarts instead of serving `/ready` `503`.

## HTTP serialization and observability
- **Context:** JSON APIs and diagnosable async operations.
- **Decision:** Serde for serialization; `tracing` and `tracing-subscriber` for structured diagnostics.
- **Reasoning:** ecosystem integration, typed data, contextual spans/events.
- **Alternatives:** manual serialization and unstructured prints.
- **Trade-offs:** explicit data model evolution and avoiding sensitive fields in logs are required.
