# Implementation decisions

- Stage 01 binds to `127.0.0.1:3000` by default so an unauthenticated foundation does not expose a network listener unintentionally.
- Configuration uses `RELAY_HOST` and `RELAY_PORT`; `RUST_LOG` configures tracing. Local dotenv loading is best-effort.
- Health means HTTP process liveness only; readiness/database checks are deferred to Stage 02.
- `AppState` is deliberately empty until a concrete shared dependency is introduced.
- No SQLx, PostgreSQL, reqwest, or queue dependency is included in Stage 01.
