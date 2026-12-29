# Backend design

## Runtime shape
Relay starts as a modular monolith: one Rust executable, one deployment unit, explicit module boundaries, and a PostgreSQL source of truth beginning in Stage 02. HTTP handlers should remain thin; domain behavior belongs with the domain modules as they are introduced. Avoid interfaces that have only one implementation until a real seam is needed.

```mermaid
flowchart LR
  Client[Producer / Operator] --> Axum[Axum HTTP server]
  Axum --> Routes[Routes and middleware]
  Routes --> Domain[Domain modules]
  Domain --> DB[(PostgreSQL via SQLx)]
  Worker[Delivery worker] --> DB
  Worker -->|HTTPS webhook| Destination[Customer endpoint]
```

The diagram represents the target architecture. In Stage 01 only the HTTP server, health route, configuration, tracing, and empty application state exist; there is no database or worker.

## Component responsibilities
- **`main.rs` / application entry point:** load dotenv for local development, initialize tracing, parse configuration, bind the listener, assemble state/router, and coordinate shutdown. It contains no product behavior.
- **HTTP server:** Tokio runs Axum on a bound TCP listener. Graceful shutdown stops accepting work and lets in-flight requests finish within Axum's behavior; later work may require explicit drain limits.
- **Routing (`startup/`, `routes/`):** map HTTP paths to handlers; routes translate transport input/output and delegate domain operations.
- **Application state (`state/`):** cloneable shared dependencies passed to handlers. Add pool/client only when their stage exists; do not put mutable business records in global state.
- **Configuration (`config/`):** parse and validate environment settings once at startup. Fail fast on malformed required values; never log secrets.
- **Database (`database/`, Stage 02):** own SQLx pool creation and connection settings. Explicit queries and migrations are preferred to hidden ORM behavior.
- **Domain modules (`modules/`, introduced as implemented):** organizations, API keys, events, destinations, and deliveries own their concepts and use cases.
- **Middleware:** cross-cutting HTTP concerns such as request IDs, authentication, and rate limiting. Add only when implemented and tested.
- **Errors:** convert expected application errors to stable HTTP responses; do not expose SQL, secrets, or stack traces to clients.
- **Workers (later):** claim durable pending delivery rows, perform bounded outbound requests, and record outcomes. Database state remains recoverable if process exits.
- **Outbound HTTP (Stage 06):** reqwest client with strict timeout and redirect/SSRF policy; destination URLs are untrusted input.
- **Observability:** tracing spans and structured events at process/request/work boundaries; metrics and diagnostics are a later stage.
- **Tests:** unit tests for deterministic behavior, HTTP tests against the router, PostgreSQL integration tests once Stage 02 exists, and end-to-end scenarios later.

## Request path and lifecycle
```mermaid
sequenceDiagram
  participant P as Producer
  participant H as Axum handler
  participant D as Domain service (planned)
  participant DB as PostgreSQL (planned)
  participant W as Worker (planned)
  participant C as Consumer (planned)
  P->>H: authenticated event request
  H->>D: validated command
  D->>DB: persist event + delivery work
  DB-->>P: commit before success response
  W->>DB: claim eligible delivery
  W->>C: signed webhook with bounded timeout
  C-->>W: HTTP response
  W->>DB: persist status and attempt
```

This target flow is not implemented. Stage 01 proves only the server bootstrap path. Later stages must preserve the invariant that event acceptance is not acknowledged before durable storage.
