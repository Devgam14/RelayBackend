# Troubleshooting

- **Port already in use:** set `RELAY_PORT` to an available local port and use that port in curl.
- **Invalid bind/config:** verify `RELAY_HOST` is an IPv4 address and `RELAY_PORT` is 0–65535; startup exits on invalid values.
- **Cannot connect:** default binds only to `127.0.0.1`; ensure server is running and request the same host/port.
- **No debug logs:** set `RUST_LOG=debug` before starting.
- **Graceful stop:** Ctrl-C locally; Unix deployments may send SIGTERM.
- **Health returns 200 but DB unavailable:** expected in Stage 01 because `/health` checks process responsiveness only; database readiness arrives in Stage 02.

For code/test failures, run `cargo test` and `cargo clippy --all-targets -- -D warnings`; include sanitized error output in a report. Never share `.env` or credentials.
