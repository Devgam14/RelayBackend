# Deployment

The current Stage 01 binary is a development foundation, not a production-ready public service: it has no authentication, TLS termination, dependency readiness, persistence, rate limit, or delivery semantics. For local use, loopback is the default. A deployment should run the compiled `relay` executable, inject configuration, bind only behind an appropriately secured network/TLS proxy, and forward SIGTERM for graceful shutdown.

Before production exposure, complete authentication, database durability/backups, tenant isolation, SSRF protections, limits, monitoring, and recovery procedures. Specific container/orchestrator packaging is intentionally undecided and not required now.
