# The event delivery problem

Relay addresses the gap between a producer committing a business change and independent consumers learning about it reliably.

| Problem | Example | Engineering implication |
|---|---|---|
| Unavailable receiver | Warehouse deployment is restarting when an order is created. | Persist first, retry later; avoid coupling the purchase response to receiver uptime. |
| Network failure | A TCP connection drops after the receiver processed the payload. | The sender cannot always know whether processing happened; retries can duplicate. |
| Duplicate events | A timeout triggers a retry after the first request was applied. | Stable event IDs and receiver idempotency are needed. |
| Lost events | Producer sends a webhook, then crashes before recording it or the receiver is down. | Durable persistence and explicit state transitions matter. |
| Slow receiver | One endpoint takes 40 seconds per request. | Bound timeouts and isolate delivery from ingestion. |
| Ordering | `order.updated` arrives before `order.created` due to retries. | Define ordering guarantees; do not imply global ordering without a design. |
| Retry behavior | A 400 configuration error is retried forever, or a 503 is abandoned. | Classify outcomes, use bounded backoff, and expose policy. |
| Delivery visibility | Support cannot tell whether a customer endpoint received an event. | Store outcome, timing, response metadata, and attempt history safely. |

HTTP delivery can provide at-least-once attempts under defined retry rules, but cannot ensure exactly-once side effects at arbitrary receivers. Consumers should deduplicate. Durable storage protects accepted events, but operational backups and recovery are also required outside the application.
