# API design

Status labels: **Implemented** means present now; **Planned** means design direction only. JSON examples are illustrative, not a compatibility promise. Errors should use a stable JSON shape such as `{"error":{"code":"...","message":"..."}}`; never reveal internal details.

| Method and URL | State / purpose | Auth |
|---|---|---|
| `GET /health` | **Implemented** process liveness. | None |
| `GET /ready` | Planned readiness including required dependencies. | None/internal access policy TBD |
| `POST /v1/events` | Planned event ingestion. | Organization API key |
| `GET /v1/events/{event_id}` | Planned event retrieval. | Organization API key; tenant scoped |
| `GET /v1/events/{event_id}/deliveries` | Planned delivery history. | Organization API key; tenant scoped |
| `GET /v1/destinations` | Planned list destinations. | Organization API key |
| `POST /v1/destinations` | Planned register destination. | Organization API key with admin permission |
| `GET /v1/destinations/{id}` | Planned retrieve destination. | Organization API key; tenant scoped |
| `PATCH /v1/destinations/{id}` | Planned update destination. | Organization API key with admin permission |
| `DELETE /v1/destinations/{id}` | Planned disable/delete destination. | Organization API key with admin permission |
| `GET /v1/organizations/me` | Planned organization context. | Organization API key |
| `POST /v1/api-keys` | Planned create key; raw value returned once. | Admin credential / control plane TBD |
| `DELETE /v1/api-keys/{id}` | Planned revoke key. | Admin credential / control plane TBD |

## Implemented health example
Request: `GET /health` (no body, no authentication). Response `200 application/json`: `{"status":"ok"}`. This indicates the HTTP handler responded, not database or worker readiness. A bind/startup failure exits the process. Other errors are not relevant to this route.

## Planned event example
Request `POST /v1/events`, `Authorization: Bearer <organization-key>`, `Idempotency-Key: order-123-created`, `Content-Type: application/json`:
```json
{"type":"order.created","data":{"order_id":"ord_123"}}
```
Planned success `202`:
```json
{"id":"<event-uuid>","status":"accepted"}
```
Possible planned errors: `400` invalid JSON/fields, `401` missing/invalid key, `409` idempotency key reused with conflicting request, `413` body too large, `429` rate limit, `500` unexpected failure, `503` persistence unavailable. Commit-before-success is required. Exact response semantics remain to be finalized before Stage 03.

Planned destination and retrieval endpoints similarly need documented schemas, pagination, auth scopes, and error mapping before implementation. Tenant mismatch should not disclose whether another tenant's object exists.
