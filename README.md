# Relay

Relay is a modular-monolith foundation for reliable event delivery over HTTP webhooks. This repository currently implements **Stage 01 only**: process configuration, structured tracing, an Axum server, a health endpoint, graceful shutdown, and tests. Event ingestion, PostgreSQL, destinations, authentication, and delivery are not implemented yet.

## Requirements

- Rust stable (edition 2024 compatible)
- Cargo

## Run locally

```sh
cargo run
curl -i http://127.0.0.1:3000/health
```

Expected response: HTTP 200 with `{"status":"ok"}`. Copy `.env.example` to `.env` to override `RELAY_HOST`, `RELAY_PORT`, or `RUST_LOG`. The default bind is loopback-only for local safety. Send Ctrl-C (or SIGTERM on Unix) to stop gracefully.

## Verify

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Engineering guide

Start with [`docs/00-foundation/IDEA.md`](docs/00-foundation/IDEA.md), then read [`docs/02-architecture/BACKEND_DESIGN.md`](docs/02-architecture/BACKEND_DESIGN.md) and [`docs/03-roadmap/STAGE_01_FOUNDATION.md`](docs/03-roadmap/STAGE_01_FOUNDATION.md). Current progress is in [`progress/CURRENT_STATUS.md`](progress/CURRENT_STATUS.md).

## Roadmap boundary

Stage 02 adds PostgreSQL, SQLx pooling and migrations. No database dependency or database behavior is part of this initial stage.
