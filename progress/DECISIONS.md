# Implementation decisions

- Stage 01 binds to `127.0.0.1:3000` by default so an unauthenticated foundation does not expose a network listener unintentionally.
- Configuration uses `RELAY_HOST` and `RELAY_PORT`; `RUST_LOG` configures tracing. Local dotenv loading is best-effort.
- Health means HTTP process liveness only (`GET /health` always returns `200` with `{"status":"ok"}` and does not check the database).
- Unavailable-database policy: **fail fast at startup, serve `503` on `/ready` at runtime**. Before binding the HTTP listener, `main` must connect to PostgreSQL and run migrations, exiting non-zero on failure. Once running, `GET /ready` executes `SELECT 1` and returns `503 Service Unavailable` with `{"status":"not_ready","checks":{"database":"unavailable"}}` when PostgreSQL is unreachable, while `GET /health` remains `200`.
- `AppState` is deliberately empty until a concrete shared dependency is introduced.
- No SQLx, PostgreSQL, reqwest, or queue dependency is included in Stage 01.
