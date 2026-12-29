# Target users

- **Product/backend teams** that emit business events and want a single integration for outbound notifications.
- **SaaS platform teams** that let customers connect their own HTTP endpoints and need tenant-scoped controls.
- **Operations and support engineers** who need evidence of delivery outcomes and a path to diagnose failures.

Initial assumptions: Relay is a server-side service for software organizations, not a consumer notification product; event payloads are supplied by the producer; organizations own their API credentials and destinations. Billing, UI, compliance certifications, and specific service-level objectives are not defined yet and must not be inferred as MVP requirements.
