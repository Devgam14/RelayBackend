# Stage 01 — Project Foundation (implementation guide)

## Objective and boundary
Create a small, runnable Rust service with configuration, structured logs, an Axum router, a process liveness endpoint, and graceful shutdown. This makes later work testable without mixing persistence or business behavior into bootstrap code. **No PostgreSQL, SQLx, event ingestion, authentication, destination, delivery worker, or reqwest client belongs in this stage.**

Prerequisites: Rust stable with edition 2024 support and Cargo. Expected files: `Cargo.toml`, `Cargo.lock`, `.env.example`, `.gitignore`, `src/main.rs`, `src/lib.rs`, `src/config.rs`, `src/state.rs`, `src/errors.rs`, `src/observability.rs`, `src/startup/{mod.rs,router.rs}`, `src/routes/{mod.rs,health.rs}`, `tests/` (reserved for later integration tests), and README. Concepts: crate targets, ownership and shared state, async runtime, route composition, environment configuration, tracing, liveness vs readiness, and signal-driven shutdown.

## Task 1: Initialize the Rust project
**Build:** a package named `relay` with library and binary targets. **Why/problem:** a stable package identity and library target make app assembly testable without launching a process. **File:** `Cargo.toml`, `src/lib.rs`, `src/main.rs`. **Implementation:** use stable Rust / edition 2024, semantic package version, and a small `main` delegating components to the library. Existing initial package was renamed from `RelayBackend` to `relay`; no product API existed to break. **Test:** `cargo metadata --no-deps --format-version 1`; `cargo check`. **Done:** both targets compile under the chosen toolchain.

Example package outline:
```toml
[package]
name = "relay"
version = "0.1.0"
edition = "2024"

[lib]
path = "src/lib.rs"

[[bin]]
name = "relay"
path = "src/main.rs"
```

## Task 2: Configure Cargo.toml
**Build:** an explicit manifest with package metadata and only needed dependencies. **Why/problem:** implicit or broad dependencies increase audit and compile burden. **File:** `Cargo.toml`. **Implementation:** pin compatible semver ranges, enable only necessary Tokio features, and keep test-only Tower under dev-dependencies. Lock dependencies for the binary application. **Test:** inspect `cargo tree`; `cargo check`. **Done:** each crate has a named role in `04-engineering/DEPENDENCIES.md`, no database/client stack is pulled in prematurely.

## Task 3: Add the initial dependencies
Use Axum for HTTP routing; Tokio macros, multi-thread runtime, TCP networking, and signal handling; Serde derive for JSON response serialization; dotenvy for optional local `.env`; tracing and tracing-subscriber with fmt/env-filter; Tower util for in-process HTTP tests. **Why:** these directly support Stage 01. **Files:** `Cargo.toml`, `Cargo.lock`. **Test:** `cargo tree -e normal`; `cargo test`. **Done:** lockfile is generated and no SQLx/PostgreSQL/reqwest/Redis dependency is added at this stage.

## Task 4: Create the source directory structure
**Build:** `config`, `startup`, `routes`, `state`, `errors`, and `observability`, plus library and binary entry points. **Why/problem:** divide bootstrap, transport, configuration, and diagnostics without creating empty future domain modules. **Files:** `src/lib.rs` and focused module files. **Implementation:** expose modules needed by `main`, keep router internals grouped, do not add `modules/events` or `workers` until implemented. **Test:** compile and `cargo fmt --check`. **Done:** each module has a concrete responsibility and imports remain acyclic/simple.

## Task 5: Implement application configuration
**Build:** typed `Config` from environment. **Why/problem:** centralized parsing gives a clear startup failure instead of scattered defaults. **File:** `src/config.rs`; `.env.example`. **Implementation:** `RELAY_HOST` defaults to `127.0.0.1`, `RELAY_PORT` to `3000`; parse and return descriptive errors. Local dotenv loading is optional and environment values remain source of truth. **Test:** test default/valid/invalid values without unsafe process-global environment mutation; launch with valid overrides and invalid port to confirm fail-fast. **Done:** invalid input is not silently ignored and local default is not public bind.

## Task 6: Implement the application state
**Build:** small cloneable `AppState` passed to Axum. **Why/problem:** dependencies need an explicit path into handlers as they are introduced. **File:** `src/state.rs`. **Implementation:** keep it empty/minimal now; later add database pool/client as real requirements appear. Avoid global mutable state. **Test:** router builds with state and clones as required by Axum. **Done:** state is explicit and contains no speculative services.

## Task 7: Initialize tracing
**Build:** one process-wide subscriber configured by `RUST_LOG`. **Why/problem:** structured logs are essential for debugging server startup and future operations; `println!` loses levels/context. **File:** `src/observability.rs`, called once from `main`. **Implementation:** use env filter with safe fallback; do not log environment values or secrets. **Test:** run `RUST_LOG=debug cargo run` and inspect startup/shutdown log; run without variable and confirm default filter. **Done:** logs carry useful message and level, and initialization occurs exactly once.

## Task 8: Create the Axum router
**Build:** application router assembled independently of network binding. **Why/problem:** in-process request tests should use the same routes as production. **Files:** `src/startup/{mod.rs,router.rs}`. **Implementation:** accept `AppState`, register health route, apply state, return `Router`. **Test:** construct router in test and issue request via Tower `ServiceExt`. **Done:** route composition has no listener/runtime side effects.

## Task 9: Implement the health endpoint
**Build:** `GET /health` returning HTTP 200 and JSON `{"status":"ok"}`. **Why/problem:** operators need a minimal liveness signal to tell whether the process responds. **File:** `src/routes/health.rs`. **Implementation:** static response with no database check. **Test:** verify status, JSON content type, and body. **Done:** semantics are documented as process liveness only; a future readiness route must check dependencies separately.

## Task 10: Implement graceful shutdown
**Build:** await Ctrl-C and Unix SIGTERM and stop serving gracefully. **Why/problem:** abrupt termination can interrupt in-flight requests and complicate deployment. **File:** `src/main.rs` or startup module. **Implementation:** select signal, log receipt, pass future to Axum `with_graceful_shutdown`; handle non-Unix compile path. **Test:** run server, send Ctrl-C and SIGTERM on Unix, verify process exits. **Done:** shutdown is observable and process exits normally; later worker draining can extend the lifecycle.

## Task 11: Start the HTTP server
**Build:** configured TCP listener, state/router, and Axum serve loop. **Why/problem:** a health function alone is not a deployable service. **File:** `src/main.rs`. **Implementation:** load dotenv best-effort, initialize tracing, validate config, bind, log address, serve with shutdown. Propagate startup errors. **Test:** `cargo run`; invalid port/bind failure is non-zero with useful error. **Done:** defaults listen only on loopback; explicit `RELAY_HOST=0.0.0.0` is an operator choice.

## Task 12: Test the health endpoint
**Build:** deterministic handler and HTTP router tests. **Why/problem:** protect externally visible behavior without needing a live port. **Files:** `src/routes/health.rs`, `tests/` if integration tests are added. **Implementation:** handler test verifies code/body; router integration test should exercise actual path and content type. **Test:** `cargo test`, plus manual `curl -i http://127.0.0.1:3000/health`. **Done:** tests pass and sample response matches README/API design.

## Stage acceptance and definition of done
- `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
- Server starts with documented defaults; `/health` is 200 JSON; Ctrl-C exits cleanly.
- Invalid config fails clearly. No Stage 02 dependency or database behavior is present.
- README, configuration, architecture, and progress documents distinguish implemented from planned behavior.

**What comes next:** Stage 02 adds PostgreSQL connection configuration, SQLx pool, migrations, and a readiness check. Do not add event persistence before database lifecycle and migration behavior are verified.
