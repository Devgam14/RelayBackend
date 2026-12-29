# Dependencies

Stage 01 direct runtime dependencies:

| Crate | Purpose | Feature choice |
|---|---|---|
| `axum` | HTTP routing and JSON responses | Default framework support. |
| `tokio` | async runtime, TCP listener, process signals | macros, multi-thread runtime, net, signal only. |
| `serde` | Serialize response DTOs | derive. |
| `dotenvy` | Optional local `.env` loading | Defaults; no production secret management claim. |
| `tracing` | Structured diagnostic events | Core API. |
| `tracing-subscriber` | Format and environment filtering | fmt and env-filter. |

Test-only `tower` util supports in-process HTTP service tests. `reqwest` is planned for Stage 06; `sqlx` and PostgreSQL support are planned for Stage 02. They are intentionally absent in Stage 01, as are Redis/Kafka/RabbitMQ clients. Cargo.lock records resolved transitive versions.
