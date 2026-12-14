# Event Source Core (ES-Core)

es-core is shorts of event source core,
minimal core for creating an event source application.

The name will be more shortened as "ESC"

ESC records every business fact as an immutable event,
reconstructs state by replaying those events,
and keeps every read model rebuildable from the log.
It is designed to grow one domain at a time
simple where it can be, partitioned where it must be.

---

## Why ESC

Most ERP systems store _current state_ and overwrite it.
ESC stores _what happened_, permanently. That gives you:

- **A complete audit trail**  
  every change is a fact in an append-only log, not a row that got overwritten.
- **Rebuildable read models**
  fix a projection bug, replay the events, and the view is correct again.
- **Fine-grained concurrency**  
  unrelated concerns live in separate streams,
  so two users editing different things don't conflict.
- **Opt-in complexity**  
  a domain with no special needs is a single stream.
  Partition it into satellites only when a client actually asks for it.
- **Multi-tenancy by construction** \
  every stream is scoped to an organisation and a site.

---

## Core ideas

### Events are the source of truth

Every command produces one or more **events**.
Events are appended to a per-stream log and never modified.
Current state is a fold over the event history.

### Records

A **record** is the state machine a stream is about.
It knows how to `apply` a historical event (rebuild state) and
`handle` a command (decide what happens next).
Records are pure: no I/O, no database, no network.

### Streams and partitioning

Each record has one or more **streams**, addressed by:

```
(org_id, site_id, record_type, record_id, sequence_number)
```

A domain starts as a single root stream (`entity|base`).
When a concern needs its own lifecycle — its own concurrency,
its own state — it becomes a **satellite** stream (`entity|contract`)
that shares the root's `record_id` and references it.
Satellites are created lazily, only when used.

### Snapshots and projections

- **Snapshots** cache a record's state at a version,
  so rehydration doesn't replay the whole history.
- **Projections** build denormalized read models from events,
  so queries are fast.

Both are derived from the event log,
and both are disposable: correctness never depends on them.

---

## Architecture at a glance

```
            ┌─────────────┐
  Clients → │  API (HTTP) │ ──► CommandDispatcher ──► Event Store (append-only)
            └─────────────┘              │                    │
                                         │                    ▼
                                   Record::handle        Event Bus
                                         │                    │
                                         ▼                    ▼
                                   Domain Events ──► Projections ──► Read Models
```

- **Domain** — pure records, events, commands. No I/O.
- **Services** — the dispatcher, dependency graph, projection runners.
- **Adapters** — Postgres event store, event bus, HTTP handlers, JWT auth.
- **App** — the composition root that wires everything together.
- **CLI** — the single entrypoint
  (`esc webserver run`, `esc identity user create`, …).

Full details, diagrams, and design decisions will be documented inside docs dir.

---

## Design principles

1. **The event log is the only source of truth.** Snapshots and projections are caches; if they vanish, they rebuild.
2. **Atomicity = stream boundary.** Fields that must change together live in the same stream; fields that don't, don't.
3. **Business rules are enforced before append.** Never in a projection — by then the write is already committed.
4. **Complexity is opt-in per domain.** A simple domain is one stream. Add satellites, dependencies, and rules only when a domain needs them.
5. **The domain layer stays pure.** No database, no network, no async in `domain/`. It is unit-testable without a server.
6. **Records are immutable by identity.** A stream's coordinates never change; reclassification is a copy-forward migration, not a rename.

---

## Status

ESC will focus developing the minimal event source core only.
As example there will be added 1 domain which is CMS domain.

---
