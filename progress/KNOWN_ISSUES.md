# Known issues

- Stage 01 has no authentication or persistence and is not suitable for public production exposure.
- `/health` does not report dependency readiness; this is intentional until Stage 02.
- Configuration currently validates an IPv4 bind address, not IPv6.
- Graceful shutdown relies on Axum's server behavior and does not yet impose an explicit in-flight request drain deadline.
- The default development port 3000 may be occupied on a developer machine; override `RELAY_PORT` as needed. This environment had an unrelated service on that port.
