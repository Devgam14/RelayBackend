# Development stages

Stages are sequential gates: implement, test, review security/correctness, and update progress before proceeding. Only Stage 01 is implemented now. The remaining descriptions are plans, not shipped behavior.

| Stage | Goal | Exit outcome |
|---|---|---|
| 01 Project Foundation | Runnable configured HTTP service, health, tracing, graceful shutdown. | Local server and tests pass. |
| 02 Database Foundation | PostgreSQL, SQLx pool/migrations, database readiness. | Clean migration and DB integration test. |
| 03 Event Ingestion | Validate authenticated-shape event request and clear errors. | HTTP contract tests. |
| 04 Event Persistence | Persist and retrieve events with idempotency groundwork. | Transactional DB tests. |
| 05 Organizations and Destinations | Tenant ownership and endpoint configuration. | Ownership constraints and security tests. |
| 06 Event Delivery | Outbound HTTP worker and test receiver. | Successful/failing delivery integration tests. |
| 07 Delivery Tracking | Persist status and attempt history. | Queryable outcome and history tests. |
| 08 Retries | Bounded, delayed retry policy. | Timing/state/failure tests. |
| 09 Authentication | Organization API keys, hashing, middleware, authorization. | Key lifecycle/security tests. |
| 10 Multitenancy | Audit and enforce isolation in all operations. | Cross-tenant negative tests. |
| 11 Observability | Metrics, diagnostics, operational dashboards/alerts. | Signals validated in local/test environment. |
| 12 Scaling | Measure concurrency and decide queue/scaling changes. | Evidence-based capacity plan and justified design. |

The detailed stage documents specify objectives, prerequisites, tasks, files, concepts, tests, acceptance, definition of done, and next step. Do not start Stage 02 until Stage 01 is verified.
