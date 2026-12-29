# Code organization

## Stage 01 files
- `src/main.rs`: process bootstrap, signal handling, bind, and serve. Keep domain logic out.
- `src/lib.rs`: crate module declarations, enabling direct router/handler testing.
- `src/config.rs`: typed parsing/defaults for process settings.
- `src/state.rs`: cloneable state passed through Axum; add dependencies only when needed.
- `src/startup/mod.rs`: public router assembly boundary.
- `src/startup/router.rs`: route registration and state wiring.
- `src/routes/mod.rs`: HTTP route module index.
- `src/routes/health.rs`: process liveness response and its focused test.
- `src/errors.rs`: shared HTTP error boundary, currently intentionally minimal until application errors exist.
- `src/observability.rs`: one-time tracing subscriber initialization.

## Growth rules
Introduce `src/modules/organizations/`, `api_keys/`, `events/`, `destinations/`, and `deliveries/` only when implementing their responsibilities. Add `webhooks/` for outbound signature/HTTP semantics and `workers/` when actual background work begins. A domain module may contain its route/DTO and explicit persistence operation until complexity warrants further files. Keep SQL visible and avoid generic repository frameworks prematurely. `migrations/` is for versioned SQL migrations from Stage 02; `tests/` for integration tests; `scripts/` for reproducible developer/operations helpers. Do not populate directories with empty placeholders.
