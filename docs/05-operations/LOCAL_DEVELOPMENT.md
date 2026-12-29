# Local development

Stage 01 requires only Rust/Cargo. Start with `cargo run`, then request `GET http://127.0.0.1:3000/health`. Configure `RELAY_HOST` and `RELAY_PORT` using environment variables or a local ignored `.env`; use a different port if occupied. Set `RUST_LOG=debug` for additional diagnostics. Use Ctrl-C to stop. No local database or destination receiver is needed yet.

Do not bind `0.0.0.0` on an untrusted network; Stage 01 has no authentication. Stage 02 will add PostgreSQL service startup and migration commands.
