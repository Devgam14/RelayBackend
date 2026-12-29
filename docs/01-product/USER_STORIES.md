# User stories

- As a producer developer, I want to submit an event once so Relay can fan it out without blocking my business transaction on consumer uptime.
- As an organization administrator, I want to configure destinations and event subscriptions so only intended systems receive data.
- As a consumer developer, I want a stable event ID and signature so I can verify and deduplicate requests.
- As an operator, I want attempt history and failure reasons so I can diagnose a destination issue.
- As a support engineer, I want organization-scoped event lookup so I can answer delivery questions without exposing another tenant's data.
- As an administrator, I want to rotate or revoke API keys without exposing their secret values.

All stories are planned. The Stage 01 health route is an operational foundation and does not implement these user workflows.
