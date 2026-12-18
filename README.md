# es-core — Architecture & Design

> **Status: early development.** Everything in this document is a design proposal and **can still change**. The concepts here are the current direction, not a frozen specification. If you're reading this to evaluate the project, treat it as "here's the thinking so far," not "here's the contract."

---

## What This Is

`es-core` is an **event-sourcing engine** for building event-sourced applications. It provides the mechanism — aggregates, events, an event store, an event bus, projections, and command dispatch — and lets the application supply the policy: what the domains are, how data is scoped, what invariants apply.

The intended usage model is **serde-like**: the engine defines traits (`Record`, `Event`, `Scope`, `EventStore`, `EventBus`, `Projection`), provides in-memory and persistent implementations, and does not own the application's domain model. A client defines its own records and events, implements the traits, and plugs into the engine. The engine ships with a small set of built-in domains (`organisation`, `sites`, `users`) and a reference domain (`cms`) that demonstrates how a downstream domain is written against the engine.

The goal is to learn event-sourced architecture by building it, use it in a real web application first, and then extract it as a reusable core.

---

## Relationship to ForgeERP

This project **began as a fork of [ForgeERP](https://github.com/Ahmadnoorkhan1/forgeerp)**. The event-sourcing primitives are derived from that project: the `Aggregate` / `AggregateRoot` traits, the `Event` trait and `EventEnvelope`, the `CommandDispatcher`, the load-decide-persist-publish loop, the in-memory event store and bus, the projection subscriber pattern, and the saga machinery. The domain aggregates and the API composition root in ForgeERP were the starting point for understanding how the pieces fit together.

The following are **original to this fork**, and are the reason it exists as a separate project rather than a copy:

1. **Scope model.** ForgeERP isolates data with a single `TenantId`. This project separates the isolation model into two scopes: an **entity** (the contracting organization) and a **site** (the isolation boundary). Data is entity-scoped or site-scoped, never site-only; an entity may exist without any sites.
2. **Separate event tables by scope.** The event store is partitioned into `entity_events` and `site_events` rather than one tenant-keyed table.
3. **Type-level event versioning.** Event versions are enum variants with explicit, testable upcast paths, not a numeric version field.
4. **Mechanism/policy separation.** The engine provides scopes and stores; whether sites exist, whether an entity must have at least one site, whether there is an HQ, and what quotas apply are application policy, not engine enforcement.
5. **Package extraction.** The engine is organized to be extracted as a reusable core (`es-core`), with the application as a separate harness — the workspace layout described below.

ForgeERP's license and copyright notices are retained. See `LICENSE` and `UPSTREAM.md`.

---

## Concepts First

Before the layout and the schema, the vocabulary. If you read only this section, you should be able to follow the rest.

### Scope

A **scope** is the isolation boundary for a stream of events. There are two kinds:

- **Entity** — the contracting organization. It holds the commercial relationship: subscriber level, quotas, and the list of sites it owns. It is the stable, external-facing identity.
- **Site** — the isolation boundary for operational data. Its details (address, phone, website, HQ flag) belong to the organization domain, but its _ID_ is the scope key that partitions operational events.

**Allowed scope configurations:**

| Configuration | `entity_events` | `site_events` | Valid?                                                                                        |
| ------------- | --------------- | ------------- | --------------------------------------------------------------------------------------------- |
| Entity only   | ✓               | unused        | **Yes** — single-location business, or a model with no site concept                           |
| Entity + site | ✓               | ✓             | **Yes** — multi-site operation                                                                |
| Site only     | ✗               | ✓             | **No** — a site has no meaning without a parent entity, and the entity is the contract holder |

An entity may have **zero** sites. A site always belongs to exactly one entity. This is a deliberate reversal of an earlier idea ("one entity must have at least one site"): in a reusable engine, that rule is policy, not structure.

### Record (the consistency boundary)

A **record** is the unit of consistency in the domain: it has an identity, owns invariants, and is loaded, updated, and persisted as a unit through its event stream. `InventoryItem` is a record; `Ledger` is a record.

_Naming note:_ this is the pattern conventionally called an **aggregate** in Domain-Driven Design. This project uses **record** for the type and `record_type` / `record_id` for its identity, reserving "entity" for the contracting organization (above). Records implement the event-sourced aggregate pattern: `handle` decides events from a command against current state, `apply` transitions state deterministically from events.

### Event and event versioning

An **event** is an immutable fact that happened. Events are versioned, and versioning is **type-level**:

- An event type is an enum over versions: `ItemCreatedEvent::V1(ItemCreatedV1) | V2(ItemCreatedV2) | …`.
- Each version is a struct. Upcasting is an explicit function on the newer version: `ItemCreatedV2::upcast_from_v1(v1) -> ItemCreatedV2`.
- The aggregate's `apply` normalizes to the current version before applying, so it only ever handles one shape; the upcast chain (`V1 → V2 → … → current`) is explicit and testable.
- The stored envelope still carries a numeric `event_version` column for the database and schema registry; the enum variant is the in-memory representation, the number is the persisted metadata.
- Old versions are kept until deliberately retired. "Retire V1" is an operational decision, not an automatic one.

This is a change from ForgeERP, where `Event::version()` returns a `u32` that is advisory metadata rather than a dispatch mechanism.

### Event store: two tables

The event store is append-only and partitioned by scope into two tables. Both are event logs — full event rows, immutable — not a scope registry and not a projection.

**`entity_events`** — entity-scoped streams (the organization record, the site list, any entity-scoped domain).

```sql
CREATE TABLE entity_events (
    event_id        UUID PRIMARY KEY,
    entity_id       UUID NOT NULL,          -- the stream key (scope)
    record_type     TEXT NOT NULL,          -- e.g. "organisation.org"
    record_id       UUID NOT NULL,
    sequence_number BIGINT NOT NULL,
    event_type      TEXT NOT NULL,          -- e.g. "organisation.org.created"
    event_version   INT  NOT NULL,          -- the numeric version (mirrors the enum variant)
    payload         JSONB NOT NULL,
    occurred_at     TIMESTAMPTZ NOT NULL,
    UNIQUE (entity_id, record_id, sequence_number)
);
```

**`site_events`** — site-scoped streams (operational domains: inventory, sales, invoicing, cms, …).

```sql
CREATE TABLE site_events (
    event_id        UUID PRIMARY KEY,
    entity_id       UUID NOT NULL,          -- denormalized parent, validated against site_id
    site_id         UUID NOT NULL,          -- the stream key (scope)
    record_type     TEXT NOT NULL,          -- e.g. "inventory.item"
    record_id       UUID NOT NULL,
    sequence_number BIGINT NOT NULL,
    event_type      TEXT NOT NULL,          -- e.g. "inventory.item.created"
    event_version   INT  NOT NULL,
    payload         JSONB NOT NULL,
    occurred_at     TIMESTAMPTZ NOT NULL,
    UNIQUE (site_id, record_id, sequence_number)
);
CREATE INDEX site_events_entity_idx ON site_events (entity_id);
```

**Why two tables rather than one with a nullable column or a discriminator:**

- Each table's `UNIQUE` constraint is exactly its stream key — non-nullable, no discriminator, and it _is_ the optimistic-concurrency guard (`ExpectedVersion::Exact`). A single table would need a nullable `site_id` (which breaks the unique constraint in Postgres) or a `scope_kind` discriminator on every query, or a `site_id = entity_id` convention (which writes a non-site value into a column that means "site").
- The two-table shape makes the scope a **structural fact** (which table) rather than a convention (which value). `StreamScope::Entity(entity_id)` → `entity_events`; `StreamScope::Site(site_id)` → `site_events`.
- The entity-level stream genuinely has no site — the record exists before any site, and owns the site list. A separate table dissolves the "what goes in `site_id` for an entity-level row?" question rather than answering it with a sentinel.

**Why `entity_id` is denormalized onto `site_events`:** org-wide queries ("all operational events for this entity across its sites") become a single indexed scan rather than a join through a site→entity mapping. It also keeps each event self-describing — entity → site → record is visible on the row — and it preserves historical truth: the event records which entity it belonged to _when it happened_, regardless of later changes to the mapping. The write path validates the pair (a site event's `entity_id` must match the site's entity) so the denormalization is a guarded invariant, not an unverified claim.

**How `entity_id` is populated:** the command carries both `entity_id` (from the authenticated context — the user's organization) and `site_id` (from the request), and the dispatcher validates that the site belongs to the entity before appending. The alternative — the command carries only `site_id` and the dispatcher resolves `entity_id` at append time — removes the mismatch possibility at the cost of a lookup per append. Either is acceptable; the first keeps the command self-describing.

### The organization and the site

- **Organization (entity scope):** the `Org` record. It holds the commercial contract — subscriber level, `max_active_users`, `max_active_sites`, and any future limits — and the list of sites it owns. Its stream lives in `entity_events`. Commands/events: `CreateOrg`, `ChangeSubscriberLevel`, `AddSite`, `RemoveSite`, `DesignateHq`.
- **Site (entity-owned, site-scoped data):** the `Site` record carries the operational details — address, phone, website, HQ flag. Its ID is the scope key for `site_events`. The site list is owned by the organization record; `SiteAdded` / `SiteRemoved` / `HqDesignated` are events in the entity stream.

**The "at least one site, exactly one HQ" rule is optional policy.** It lives in the built-in `organisation` domain's `Org` record `handle` — _if_ that domain is used. The engine's two-scope mechanism works without it: an entity-only deployment has no sites and the rule is vacuous; an adopter who models sites differently supplies their own organization domain. The engine enforces only **scope consistency** (a site event's `entity_id` matches the site's entity), which is a data-integrity rule, not a policy one.

### Mechanism and policy

This is the organizing principle of the whole design:

|             | **Mechanism (engine)**                                         | **Policy (application / domain)**          |
| ----------- | -------------------------------------------------------------- | ------------------------------------------ |
| Scope       | `Scope` type, `Entity`/`Site` variants, two event tables       | Which scopes a domain uses                 |
| Record      | `Record` trait (`handle`, `apply`), `RecordRoot`               | The records, their invariants              |
| Event       | `Event` trait, versioned enums, `EventEnvelope`                | The event types and their versions         |
| Store / bus | `EventStore` / `EventBus` traits, in-memory + persistent impls | Which implementation, how configured       |
| Dispatch    | `CommandDispatcher` — load, decide, persist, publish           | Which commands, from where                 |
| Projections | `Projection` trait, subscriber loop                            | Which read models, built from which events |
| Sites       | Two scopes available                                           | Whether sites exist, min/max, HQ, quotas   |

The engine never hardcodes "site" or "organization" as business concepts. `Scope` is generic; the application chooses `StreamScope::Entity(EntityId) | Site(SiteId)`. The built-in `organisation` / `sites` / `users` domains are _clients_ of the engine — privileged by shipping with it, not by engine knowledge — and the `cms` domain is the reference example of a downstream domain.

---

## Planned Workspace Layout

```
src/
  main.rs                 # harness: build services, start the web app
  engine/                 # the future es-core crate — imports nothing from domain/ or app/
    record.rs             # Record, RecordRoot traits
    event.rs              # Event trait, EventEnvelope, versioned-event helpers
    scope.rs              # Scope trait, EntityId, SiteId, StreamScope
    errors.rs             # DomainError
    store.rs              # EventStore trait, InMemoryEventStore
    bus.rs                # EventBus trait, InMemoryEventBus
    dispatch.rs           # CommandDispatcher
    projection.rs         # Projection trait
    saga.rs               # Saga trait, SagaRepository
    adapters/             # Postgres/Redis impls, feature-gated
  domain/
    organisation/         # Org record: contract, quotas, site list (optional policy)
    sites/                # Site record: operational details
    users/                # User record: auth
    cms/                  # reference domain — depends only on engine
  app/                    # the web harness — imports engine and domain
    services.rs           # composition root (AppServices)
    routes/               # HTTP handlers
    auth/                 # credential store, org registry, invites
    dto.rs
    errors.rs
```

**The dependency rule:** `engine/` imports nothing from `domain/` or `app/`; `domain/` imports only `engine/`; `app/` imports both. The test for whether the extraction is ready: delete `app/` and `engine/` + `domain/` still compile and pass their tests.

The engine is layered (`record`/`event`/`scope`/`store`/`bus`/`dispatch`/`projection`/`saga`); the domains are per-module (`organisation`, `sites`, `users`, `cms`), preserving the boundary enforcement ForgeERP gets from per-domain crates while allowing the eventual `git mv` of `engine/` into a standalone `es-core` crate. When extracted, `es-core` is the engine; the built-in domains either move with it (as a starter kit) or stay in the application; `cms` stays as the example.

---

## Process Flow

**Command (write):** HTTP handler builds the command with `entity_id` (auth context) and `site_id` (request) → authorizes → `services.dispatch` → dispatcher loads the stream from the scope's table, validates the stream, rehydrates the record (`make_record` + `apply` each historical event, upcasting versions), calls `record.handle(command)`, persists the decided events as `UncommittedEvent`s with `ExpectedVersion::Exact(last)`, publishes committed events as envelopes to the bus → returns committed events.

**Projection (read):** the bus subscriber loop receives envelopes, routes by `record_type` / `aggregate_type` string, calls `projection.apply_envelope(&env)` on the relevant projection(s), broadcasts a `RealtimeMessage` (lossy), and triggers event-driven work (e.g. the inventory anomaly runner). Queries call `services.<domain>_list(scope)` / `_get(scope, id)` against the materialized read model — never replaying the stream.

**Saga:** a second independent bus subscriber correlates events, rehydrates saga state from the saga repository, calls `react` to get `SagaAction`s (`Emit`, `Command`, `Compensate`, `Complete`), and executes commands through the same dispatcher. The Sales→AR saga (order → invoice → journal entry) is the reference.

**Realtime:** `tenant_sse_stream` equivalent filters `RealtimeMessage` by scope and forwards SSE events; lossy, best-effort — the event store remains the source of truth.

---

## Open Questions / Known Rough Edges

- **Sync/async dispatch split** — the sync `dispatch` path is in-memory only; persistent mode requires `dispatch_async`. The call-site leak is a rough edge to resolve.
- **Read models in persistent mode** — most projections still use in-memory read-model stores even with a persistent event store; they rebuild from the event log on restart. Only the operational projections are DB-backed so far.
- **Upcast placement** — whether version upcasting happens inside `apply` (per-event) or at load before `apply` is a design choice; the upcast chain (`V1 → V2 → …`) should be explicit either way.
- **Quota enforcement** — whether org quotas are enforced in the `Org` record's `handle` (strict, synchronous, requires the record to see usage) or in the application layer against a projection (pragmatic, eventual). The current lean is the application layer, with the stricter option documented.
- **Scope registry** — a `site_directory` projection is useful for queries and for validating `site_id → entity_id` on append; it is a projection, not an FK target — the event store keys by opaque scope IDs and does not reference derived views.
- **Event version retirement** — old enum variants accumulate; retiring a version is an operational decision with a migration path, not yet specified.

---

## Summary

`es-core` is a forked, re-architected event-sourcing engine: mechanism in the engine, policy in the domains; two scope-partitioned event tables (entity and site; entity-only or entity+site, never site-only); type-level event versioning with explicit upcasts; records as consistency boundaries; and a built-in organization/site/user model where the "at least one site, exactly one HQ" invariant is optional policy rather than engine structure. It is being built as a web application first, with the engine kept extraction-ready by a strict dependency rule, and with `cms` as the reference domain that proves the engine is usable from outside.

**Everything above is still in development and can change.** If you have a comment on the design, the concepts section is the place to start — the layout, schema, and flow sections are expected to follow from it.
