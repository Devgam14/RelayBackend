# Use cases

## Submit a business event (planned)
Producer authenticates, sends event type and JSON payload, and receives a stable event identifier only after persistence. Invalid requests receive a clear client error; persistence failures must not look successful.

## Register a destination (planned)
Organization administrator supplies an HTTPS endpoint, subscription rules, and signing configuration. Relay validates and stores it while defending against unsafe network targets.

## Deliver and diagnose (planned)
Worker creates a per-destination delivery, performs a bounded request, stores a sanitized response outcome, and schedules eligible retries. An authorized user can inspect attempts.

## Check process health (implemented in Stage 01)
An unauthenticated `GET /health` returns HTTP 200 and `{"status":"ok"}` while the process can answer HTTP requests. It does not assert future database or worker health.
