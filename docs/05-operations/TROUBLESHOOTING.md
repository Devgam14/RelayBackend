# Troubleshooting

- **Port already in use:** set `RELAY_PORT` to an available local port and use that port in curl.
- **Invalid bind/config:** verify `RELAY_HOST` is an IPv4 address and `RELAY_PORT` is 0–65535; startup exits on invalid values.
- **Cannot connect:** default binds only to `127.0.0.1`; ensure server is running and request the same host/port.
- **No debug logs:** set `RUST_LOG=debug` before starting.
- **Graceful stop:** Ctrl-C locally; Unix deployments may send SIGTERM.
- **Process exits on startup with `PoolTimedOut` or migration error:** expected under the unavailable-database policy (fail fast at startup). Ensure PostgreSQL is running, reachable, and matches `DATABASE_URL` before starting Relay.
- **Health returns 200 but DB unavailable:** expected; `/health` checks process liveness only. Use `/ready`, which returns `503 Service Unavailable` with `{"status":"not_ready","checks":{"database":"unavailable"}}` when the database is unreachable at runtime.

For code/test failures, run `cargo test` and `cargo clippy --all-targets -- -D warnings`; include sanitized error output in a report. Never share `.env` or credentials.
