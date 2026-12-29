# Development setup

1. Install stable Rust with Cargo and a toolchain supporting edition 2024.
2. Clone/open the repository; no external service is needed for Stage 01.
3. Optionally `cp .env.example .env` and adjust local settings.
4. Run `cargo run` and verify `curl -i http://127.0.0.1:3000/health` returns 200 JSON.
5. Run checks: `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.

Stage 02 will add PostgreSQL setup and migration instructions. Do not configure production secrets in local files or commit `.env`.
