# Testing strategy

- **Unit tests:** test deterministic logic (configuration parsing, validation, retry calculations, state transitions) near code. Fast and no external services.
- **HTTP endpoint tests:** build the Axum router and issue in-process requests through Tower. Verify method/path, status, headers, JSON, error shape, and auth behavior. Stage 01 health is tested this way as well as directly.
- **Integration tests:** test boundaries with real PostgreSQL and migrations once available. Use a disposable database, isolate test data, and verify transactions/constraints; do not silently skip required tests.
- **Failure scenario tests:** simulate unavailable DB, malformed requests, receiver timeouts, non-2xx outcomes, duplicate requests, process restarts, and concurrent claims. These establish reliability behavior.
- **End-to-end tests:** run the service and a local HTTP receiver to validate producer-to-delivery flows across routing, persistence, worker, and receiver. Keep focused; these are slower but prove system contracts.

Suggested gates: `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`. Stage 01 requires no database; later DB integration tests require an explicitly configured disposable PostgreSQL instance. Tests must not call arbitrary public destinations or require production credentials.
