# Configuration

Configuration is environment-based and parsed once at process startup. `.env.example` documents local values; dotenvy is optional and `.env` is ignored by git. Deployment environments should inject values through their secret/configuration facility.

| Variable | Stage | Default | Meaning |
|---|---|---|---|
| `RELAY_HOST` | 01 | `127.0.0.1` | IPv4 address to bind; public binding must be an explicit deployment choice. |
| `RELAY_PORT` | 01 | `3000` | HTTP TCP port. |
| `RUST_LOG` | 01 | `relay=info,tower_http=info` fallback | tracing filter. |
| `DATABASE_URL` | 02 planned | none | PostgreSQL connection string; never print it. |

Invalid values fail startup with a clear message. Do not put secret values in committed example files or logs. Add configuration only alongside the feature using it.
