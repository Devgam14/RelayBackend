# Data flow

## Planned event flow
1. Producer sends event JSON with organization credential and optional idempotency key.
2. HTTP boundary enforces content type, size, and schema shape; authentication resolves organization.
3. Domain validation checks event type and tenant context.
4. A database transaction stores immutable event and creates eligible delivery records; uniqueness constraints handle duplicate keys.
5. After commit, Relay returns event ID and accepted status.
6. Worker claims delivery, sends signed payload to destination, and writes attempt/outcome.
7. Retryable failures become eligible at a future time; terminal outcome remains inspectable.

## Stage 01 flow
Process reads environment, initializes logs, binds listener, routes `GET /health`, and responds with process liveness. It stores no event data. The health endpoint currently indicates only that the HTTP process is serving requests.

Never log full payloads or credentials by default. Exact status transition and transactional claiming design will be documented before delivery implementation.
