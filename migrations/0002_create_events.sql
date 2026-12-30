CREATE TABLE events (
    id              UUID PRIMARY KEY,
    organization_id UUID NOT NULL REFERENCES organizations(id),
    event_type      TEXT NOT NULL,
    payload         JSONB NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    idempotency_key TEXT
);

-- stops one organization using the same key twice
CREATE UNIQUE INDEX events_org_idempotency_key
    ON events (organization_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;

-- makes "this organization's newest events" fast
CREATE INDEX events_org_created_at
    ON events (organization_id, created_at DESC);