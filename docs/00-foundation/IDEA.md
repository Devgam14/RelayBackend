# Relay: the idea

## What Relay is
Relay is a service that accepts an application's events, durably records them, and forwards them as HTTP webhooks to configured destination applications. The producer integrates once with Relay; destinations are managed independently. Delivery results and attempts become inspectable rather than disappearing into application logs.

## The problem and why it matters
An application often needs to notify other systems after a business action. A direct HTTP call couples the producer's request to the receiver's availability and response time. If a receiver is offline, a network drops, or the producer crashes between committing a purchase and sending a notification, the systems can disagree. Missing or duplicated notifications can mean unsynchronized inventory, delayed fulfillment, or an unprocessed payment status. Reliable delivery is therefore a correctness and operational concern, not merely an HTTP client call.

## Who needs it
Teams building SaaS products, commerce systems, payment integrations, and internal platforms need a dependable way to notify their own services or customer-managed endpoints. Relay is intended for software teams that want explicit event delivery, retries, and history without each product team rebuilding that machinery.

## How it works
1. A producer authenticates and submits an event to Relay.
2. Relay validates and persists it under an organization.
3. Relay selects eligible destinations subscribed to the event.
4. A worker sends a signed HTTP request to each destination.
5. Relay records outcome and attempt history; retry policy schedules eligible failures.

The first release is not this complete flow: Stage 01 is only a runnable HTTP foundation. The later stages build each prerequisite in order.

## Examples
- A store emits `order.created`; a warehouse system receives it to begin fulfillment.
- A billing application emits `invoice.paid`; a customer's accounting integration updates its ledger.
- An identity system emits `user.updated`; downstream product services synchronize a profile.

## Why delivery is difficult
Remote endpoints are independently operated and can be slow, unavailable, misconfigured, or reachable only intermittently. Networks fail ambiguously: the receiver may have processed a request even when Relay did not receive its response. Retrying can duplicate work, so stable event IDs and consumer idempotency matter. Ordering, bounded retry schedules, destination security, durable state, and actionable history all require deliberate design.

## Eventual product
The long-term product should give organizations a secure API, durable event and delivery history, destination controls, signed webhooks, configurable retry policies, operational visibility, and predictable scaling. It should make guarantees and limits explicit; it must not claim exactly-once delivery across arbitrary HTTP receivers.
