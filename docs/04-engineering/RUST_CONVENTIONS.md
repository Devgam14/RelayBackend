# Rust conventions

- **Naming:** `snake_case` modules/functions/variables; `UpperCamelCase` types/traits; `SCREAMING_SNAKE_CASE` constants. Crate/package name is lowercase `relay`.
- **Modules:** group by responsibility and keep public API small. Prefer nearby focused tests. Avoid empty modules and circular dependencies.
- **Errors:** use `Result<T, E>` for fallible operations and `?` for propagation. Convert errors at boundaries with context; do not panic on user input or routine dependency failure. Reserve `expect` for unrecoverable invariant/setup cases with useful message.
- **Result/Option:** handle `None` intentionally; do not use unwrap chains in runtime code. Use `Option` when absence is expected, `Result` when operation may fail.
- **Async:** await I/O; avoid blocking work on Tokio executor threads. Do not spawn detached tasks without lifecycle/error handling. Bound outbound operations and concurrency.
- **Ownership/borrowing:** prefer borrowing for read-only access and owned data at task/HTTP boundaries. Clone small handles such as pools/state, not large payloads unnecessarily. Use `Arc` only when actual shared ownership is needed.
- **Documentation:** document public module/API intent and non-obvious guarantees, especially delivery and tenant invariants. Comments explain why, not restate code.
- **Tests:** descriptive behavior-oriented names; assert externally observable outcomes. Use isolated DBs for integration tests, no test-order dependencies, and test failure paths.
- **Dependencies:** justify each direct dependency in `DEPENDENCIES.md`, minimize feature flags, commit Cargo.lock for this application, review upgrades, and do not add infrastructure clients ahead of their stage.
- **Style:** run `cargo fmt`; keep functions straightforward; prefer readable explicit SQL and types over clever generics or abstraction layers without multiple real use cases.
