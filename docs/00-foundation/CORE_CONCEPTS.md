# Core concepts

- **Organization** — tenant boundary representing a customer/team. It owns keys, events, and destinations.
- **API key** — secret credential used by a producer to authenticate API requests. Store only a one-way hash; show raw material only at creation.
- **Event** — immutable business notification with an identifier, type, timestamp, and JSON payload.
- **Producer** — application that submits events to Relay.
- **Consumer** — application that receives and processes delivered events.
- **Destination** — configured receiver URL and subscription/security settings, owned by an organization.
- **Webhook** — an HTTP request carrying an event to a destination.
- **Delivery attempt** — one network attempt to deliver an event to a destination, with timing and result.
- **Idempotency** — treating repeated requests with the same stable key as one logical operation. It prevents duplicate effects only when implemented end-to-end.
- **Retry** — another delivery attempt after a retryable failure, subject to delay, limits, and policy.
- **Event status** — lifecycle state of an accepted event (for example accepted or processing); should not be confused with individual endpoint results.
- **Delivery status** — state of one event-to-destination delivery, such as pending, succeeded, or exhausted.
- **Queue** — durable or in-memory work waiting for processing. Initially PostgreSQL is planned as durable source of truth; no broker is in Stage 01.
- **Worker** — background process that claims pending deliveries and sends outbound requests.

Relationship: a producer authenticates as an organization, submits an event, and Relay stores it. The event may match multiple organization-owned destinations. Each matching event/destination pair has a delivery lifecycle and one or more attempts handled by workers. Retries create more attempts, not new business events. Status and history make that lifecycle visible.
