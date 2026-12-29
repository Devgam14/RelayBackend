# Database design

PostgreSQL becomes the durable source of truth in Stage 02. No schema or migration exists in Stage 01. The following is a proposed MVP schema, to refine before migrations; UUID identifiers and UTC timestamps are suggested, not yet committed implementation details.

## Proposed MVP tables

### `organizations`
Purpose: tenant root. Columns: `id UUID PRIMARY KEY`, `name TEXT NOT NULL`, `created_at TIMESTAMPTZ NOT NULL`, `updated_at TIMESTAMPTZ NOT NULL`. No cross-tenant relation is implicit; child rows reference organization. Index: primary key; name index only if a real lookup requires it.

### `api_keys`
Purpose: organization credentials. Columns: `id UUID PRIMARY KEY`, `organization_id UUID NOT NULL REFERENCES organizations(id)`, `name TEXT NOT NULL`, `key_hash BYTEA NOT NULL UNIQUE`, `created_at TIMESTAMPTZ NOT NULL`, nullable `revoked_at TIMESTAMPTZ`. Never store raw key material. Index on `(organization_id, revoked_at)` for administrative listing.

### `events`
Purpose: accepted immutable producer event. Columns: `id UUID PRIMARY KEY`, `organization_id UUID NOT NULL REFERENCES organizations(id)`, `event_type TEXT NOT NULL`, `payload JSONB NOT NULL`, `created_at TIMESTAMPTZ NOT NULL`, nullable `idempotency_key TEXT`. Unique `(organization_id, idempotency_key)` where key is non-null; index `(organization_id, created_at DESC)` for scoped history. Payload limits and retention need product decisions.

### `destinations`
Purpose: configured organization-owned webhook receiver. Columns: `id UUID PRIMARY KEY`, `organization_id UUID NOT NULL REFERENCES organizations(id)`, `name TEXT NOT NULL`, `url TEXT NOT NULL`, `enabled BOOLEAN NOT NULL`, subscription representation to be decided, `created_at`, `updated_at` as `TIMESTAMPTZ NOT NULL`. Index `(organization_id, enabled)`. Secret material must be protected; exact encryption/key management is a pre-production decision. URL safety is a runtime security requirement.

### `deliveries`
Purpose: one event-to-destination lifecycle. Columns: `id UUID PRIMARY KEY`, `organization_id UUID NOT NULL REFERENCES organizations(id)`, `event_id UUID NOT NULL REFERENCES events(id)`, `destination_id UUID NOT NULL REFERENCES destinations(id)`, `status TEXT NOT NULL` (constrained to documented states), `attempt_count INTEGER NOT NULL DEFAULT 0 CHECK (attempt_count >= 0)`, nullable `next_attempt_at TIMESTAMPTZ`, `created_at`, `updated_at` required timestamps. Unique `(event_id, destination_id)`; indexes for due work `(status, next_attempt_at)` and tenant history `(organization_id, created_at DESC)`. Use composite tenant-aware foreign keys/constraints where needed to prevent cross-organization references.

### `delivery_attempts`
Purpose: append-only attempt evidence. Columns: `id UUID PRIMARY KEY`, `delivery_id UUID NOT NULL REFERENCES deliveries(id)`, `attempt_number INTEGER NOT NULL CHECK (attempt_number > 0)`, `started_at TIMESTAMPTZ NOT NULL`, nullable `finished_at`, nullable `http_status SMALLINT`, nullable `error_code TEXT`, nullable `response_excerpt TEXT` with strict size and redaction rules. Unique `(delivery_id, attempt_number)`, index `(delivery_id, attempt_number)`. Do not retain arbitrary response bodies by default.

## Tenant isolation
Every tenant-owned row carries `organization_id` where it supports safe scoped access. Queries must always constrain organization, and joins must not trust a caller-supplied child ID alone. Foreign keys ensure relationships exist; composite constraints can additionally bind child ownership to same tenant. Authentication is not a substitute for query scoping. PostgreSQL row-level security is not assumed for MVP and would require explicit policy/testing design.

## Future schema considerations
Retention/partitioning, audit log, key rotation metadata, encrypted destination secrets, delivery lease ownership, dead-letter/replay controls, and per-tenant quotas may become necessary based on scale and product requirements. Do not add these tables preemptively. Keep migrations additive and reviewed; decide deletion/retention semantics before launch.
