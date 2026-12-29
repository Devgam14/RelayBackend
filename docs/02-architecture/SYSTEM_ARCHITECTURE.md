# System architecture

The initial deployment is one stateless Rust application process backed by PostgreSQL when that stage arrives. The executable exposes HTTP and later runs background delivery workers in the same deployable unit. Persisted work, not process memory, is the recovery boundary. Multiple instances can be considered after database claiming/locking semantics and operational requirements are designed.

```mermaid
flowchart TB
  Producer -->|HTTPS, API key| Relay[Relay modular monolith]
  Relay -->|SQL| Postgres[(PostgreSQL)]
  Relay --> Worker[In-process delivery worker, planned]
  Worker -->|HTTPS, signed event| Customer[Customer destination]
```

No broker, cache, container orchestrator, or separate service is required for the initial architecture. HTTPS termination and deployment topology are environment-specific and must be documented before production exposure. Stage 01's default loopback bind avoids accidental public exposure.
