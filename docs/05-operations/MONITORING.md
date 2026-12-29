# Monitoring

Stage 01 emits tracing logs for startup, bound address, shutdown signal, and stop. `/health` is process liveness only and does not check dependencies. There are no metrics, readiness endpoint, delivery backlog, or alerts yet.

Later operations should monitor request rates/errors/latency, database availability/pool pressure, due and overdue deliveries, attempt outcomes, retry exhaustion, and worker saturation. Avoid high-cardinality labels and payload/credential leakage. Stage 11 formalizes metrics and alert thresholds against service objectives.
