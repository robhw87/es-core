# Event-Sourcing Core Engine — Design Summary

> Domain-agnostic event-sourcing core library in Rust, foundation for a commercial
> multi-tenant ERP for SMEs. Also serves as a Rust-skills showcase.

---

## 1. Project Goal

Build a **reusable event-sourcing core** (a contract) that ERP domains build on top of:

- `event-core` — engine only: traits, keys, store contracts. Knows **no** domains.
- Domains — orgs, sites, items, CMS — implement the traits.
- One wired `examples/` app proves it composes end-to-end.

The core is the moat: every customer's data lives inside its contract. Treat its
public API as a versioned contract.

---

## 2. Architecture

### Crate Structure

| Crate | Contains | Why |
| :--- | :--- | :--- |
| `event-core` | `RecordEvent`, `RecordCtx`, `Record`, `Command`, `RecordType`, `AggregateRef`, tenant/principal types, store traits, entity-projection trait | Domain-agnostic engine |
| `event-orgs` | `Organisation` aggregate (contract: max_users, max_sites, plan) | Domain |
| `event-sites` | `Site` aggregate (addresses, contacts, locations) | Domain |
| `event-items` | `Item` base + aspects (`base`, `inventory`, `planning`) | Domain |
| `event-cms` | Content domain (showcase + product) | Domain |
| `examples/` | One wired end-to-end app | Proof it composes |

### Layer Ownership

| Concern | Owner |
| :--- | :--- |
| Envelope (columns), tenancy keys, principal | **Core** (infrastructure contract) |
| Payload (data), payload versioning | **Domains** (type-encoded) |
| `Organisation`, `Site`, `Item` aggregates | **Domains** (not core — they have lifecycles/events) |

**Rule:** `org_id` / `site_id` are infrastructure *keys* in the core; the
`Organisation` / `Site` *aggregates* are domains with their own event streams.
Don't move aggregates into the core just because their IDs are core types.

---

## 3. Core Type Model

- **`record_id`** (UUID) = **global entity identity** (e.g. one item).
- **`record_type`** = `"domain|subdomain"` string, e.g. `item|base`, `item|inventory`.
- **`(record_type, record_id)`** = **stream identity**.
  Same `record_id` in multiple record types = multiple independent streams
  (aggregate-per-aspect: small, fast, atomic).
- **`AggregateRef`** = `(org_id, site_id, record_type, record_id)` — the stream key.
  (Name TBD; avoid "StreamKey" if it grates.)
- **`site_id = NULL`** = org-scoped stream (org contract only).
- **`RecordType`** = newtype with **private field + validating constructor**
  (normalizes case/whitespace). No core enum for domains (open-world extension).
  Optional downstream registry rejects unknown types at runtime (prevents phantom streams).

### Versioning — Two Separate Axes

| Axis | Lives in | Versioned by |
| :--- | :--- | :--- |
| **Envelope version** (`envelope_version` column) | Core | Core-stamped; hard error on unknown |
| **Payload version** | Domain type (`OrgsBase::V1 \| V2`) | Upcast in `apply`; never a bare `u32` in the trait |

---

## 4. Core Traits (shape)

```rust
pub trait RecordEvent: Clone + Send + Sync + Serialize + DeserializeOwned + Debug {
    type Ctx: RecordCtx;
    type Error: std::error::Error + Send + Sync + 'static;
    fn event_type(&self) -> &'static str;
    fn occurred_at(&self) -> OffsetDateTime;
}

pub trait RecordCtx: Clone + Send + Sync + Serialize + DeserializeOwned + Debug {
    fn upcast(self) -> Self;
    fn schema_version(&self) -> u32;
}

pub trait Record: Default + Clone + Send + Sync {
    type Event: RecordEvent;
    fn record_type() -> RecordType;          // static assoc fn
    fn apply(&mut self, event: &Self::Event); // infallible; upcast inside
}

pub trait Command: Clone + Send + Sync + Debug {
    type Event: RecordEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    fn handle(&self, state: &impl RecordState) -> Result<Vec<Self::Event>, Self::Error>;
}

```markdown
# Event-Sourcing Core Engine — Design Summary

> Domain-agnostic event-sourcing core library in Rust, foundation for a commercial
> multi-tenant ERP for SMEs. Also serves as a Rust-skills showcase.

---

## 1. Project Goal

Build a **reusable event-sourcing core** (a contract) that ERP domains build on top of:

- `event-core` — engine only: traits, keys, store contracts. Knows **no** domains.
- Domains — orgs, sites, items, CMS — implement the traits.
- One wired `examples/` app proves it composes end-to-end.

The core is the moat: every customer's data lives inside its contract. Treat its
public API as a versioned contract.

---

## 2. Architecture

### Crate Structure

| Crate | Contains | Why |
| :--- | :--- | :--- |
| `event-core` | `RecordEvent`, `RecordCtx`, `Record`, `Command`, `RecordType`, `AggregateRef`, tenant/principal types, store traits, entity-projection trait | Domain-agnostic engine |
| `event-orgs` | `Organisation` aggregate (contract: max_users, max_sites, plan) | Domain |
| `event-sites` | `Site` aggregate (addresses, contacts, locations) | Domain |
| `event-items` | `Item` base + aspects (`base`, `inventory`, `planning`) | Domain |
| `event-cms` | Content domain (showcase + product) | Domain |
| `examples/` | One wired end-to-end app | Proof it composes |

### Layer Ownership

| Concern | Owner |
| :--- | :--- |
| Envelope (columns), tenancy keys, principal | **Core** (infrastructure contract) |
| Payload (data), payload versioning | **Domains** (type-encoded) |
| `Organisation`, `Site`, `Item` aggregates | **Domains** (not core — they have lifecycles/events) |

**Rule:** `org_id` / `site_id` are infrastructure *keys* in the core; the
`Organisation` / `Site` *aggregates* are domains with their own event streams.
Don't move aggregates into the core just because their IDs are core types.

---

## 3. Core Type Model

- **`record_id`** (UUID) = **global entity identity** (e.g. one item).
- **`record_type`** = `"domain|subdomain"` string, e.g. `item|base`, `item|inventory`.
- **`(record_type, record_id)`** = **stream identity**.
  Same `record_id` in multiple record types = multiple independent streams
  (aggregate-per-aspect: small, fast, atomic).
- **`AggregateRef`** = `(org_id, site_id, record_type, record_id)` — the stream key.
  (Name TBD; avoid "StreamKey" if it grates.)
- **`site_id = NULL`** = org-scoped stream (org contract only).
- **`RecordType`** = newtype with **private field + validating constructor**
  (normalizes case/whitespace). No core enum for domains (open-world extension).
  Optional downstream registry rejects unknown types at runtime (prevents phantom streams).

### Versioning — Two Separate Axes

| Axis | Lives in | Versioned by |
| :--- | :--- | :--- |
| **Envelope version** (`envelope_version` column) | Core | Core-stamped; hard error on unknown |
| **Payload version** | Domain type (`OrgsBase::V1 \| V2`) | Upcast in `apply`; never a bare `u32` in the trait |

---

## 4. Core Traits (shape)

```rust
pub trait RecordEvent: Clone + Send + Sync + Serialize + DeserializeOwned + Debug {
    type Ctx: RecordCtx;
    type Error: std::error::Error + Send + Sync + 'static;
    fn event_type(&self) -> &'static str;
    fn occurred_at(&self) -> OffsetDateTime;
}

pub trait RecordCtx: Clone + Send + Sync + Serialize + DeserializeOwned + Debug {
    fn upcast(self) -> Self;
    fn schema_version(&self) -> u32;
}

pub trait Record: Default + Clone + Send + Sync {
    type Event: RecordEvent;
    fn record_type() -> RecordType;          // static assoc fn
    fn apply(&mut self, event: &Self::Event); // infallible; upcast inside
}

pub trait Command: Clone + Send + Sync + Debug {
    type Event: RecordEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    fn handle(&self, state: &impl RecordState) -> Result<Vec<Self::Event>, Self::Error>;
}
```

Key Trait Decisions

· No is_retired on RecordEvent or Record. Retirement is domain state
  (active: bool field, reversible). The engine checks it via the entity projection.
· Version lives in the payload type, not the trait. RecordEvent has no event_version.
· Command is separate from Event and Record.
  Commands encode intent (RegisterOrg, CreateContract — one struct per operation,
  or a dedicated command enum whose variants name the operation).
  Events = facts. Context/payload = data.
· No trait on V1 / V2 — versions are a closed set (enum);
  traits are for open sets (domain boundary).
· Command::handle returns Vec<Event> — supports zero/many events and
  rejection before append.

Layering

Layer Kind Open or closed?
RecordCtx trait Trait Open — one impl per domain
OrgsCtx enum Enum Closed — exhaustive match
OrgsBase::V1 | V2 Enum Closed — exhaustive match
OrgsBaseV1, OrgsBaseV2 Structs Concrete leaves

---

5. Event Store Schema (Postgres)

```sql
CREATE TABLE esc.main (
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    org_id UUID NOT NULL,
    site_id UUID,                          -- NULL = org-scoped stream
    record_id UUID NOT NULL,
    record_type TEXT NOT NULL,             -- 'domain|subdomain'
    sequence_number BIGINT NOT NULL,       -- per-stream, > 0
    event_type TEXT NOT NULL,
    envelope_version INTEGER NOT NULL DEFAULT 1,
    occurred_at TIMESTAMPTZ NOT NULL,      -- event time (replay)
    payload JSONB NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}',  -- NOT NULL (default doesn't block nulls)
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),  -- append time (audit)

    CONSTRAINT record_sequence_positive CHECK (sequence_number > 0),
    CONSTRAINT record_stream_unique
        UNIQUE NULLS NOT DISTINCT (org_id, site_id, record_type, record_id, sequence_number),
    CONSTRAINT record_type_format CHECK (record_type ~ '^[^|]+\|[^|]+$'),
    CONSTRAINT event_type_not_empty CHECK (event_type != ''),
    CONSTRAINT envelope_version_positive CHECK (envelope_version >= 1)
);

CREATE INDEX main_stream_idx
    ON esc.main (org_id, site_id, record_type, record_id, sequence_number);
CREATE INDEX main_occurred_idx
    ON esc.main (org_id, occurred_at);
```

Critical Fixes Applied

· UNIQUE NULLS NOT DISTINCT — without it, org-scoped streams
  (site_id IS NULL) have broken optimistic concurrency.
· metadata NOT NULL — DEFAULT alone permits explicit nulls.
· envelope_version = envelope only — core-stamped, validated on append.
  Payload versioning is type-encoded in the domain.
· Per-stream sequence_number + retry-on-unique-violation = append algorithm.
  Document in the store trait; downstream impls will copy it.

Stream-Key Contract (document this)

record_id is a globally unique entity id; record_type selects which aspect's
stream the event belongs to. (record_type, record_id) is the stream identity;
the same record_id may appear in multiple record types, each an independent
stream. site_id IS NULL denotes an org-scoped stream. Cross-stream correlation
by record_id is the projection's responsibility; the store does not enforce
that a referenced entity exists — the command layer (or entity registry) validates
existence before appending aspect events.

---

6. Entity Projection (Base-as-Root)

Each domain has one base projection table, named {domain}_base
(e.g. items_base, organisations_base, sites_base).
No generic esc.entity.

Rules

1. Written only by that domain's {domain}|base stream's apply.
2. Carries base domain fields + active flag (reversible).
3. Serves as FK target for that domain's aspects (record_id references it).
4. Engine reads it (same transaction, SELECT … FOR UPDATE) to reject aspect
   appends when active = false.

Why It Exists

· FK target aspects need (streams aren't FK-able; rows are).
· Centralized O(1) active-check (vs replaying base stream per append).
· Enforces "base must exist" structurally.
· Join key for cross-aspect projections.
· Cheap to rebuild from base events (derived, not authoritative).

Invariant

Entity exists + active = true → aspects may append.
Base creates the row; aspects only read it.

Reversible Lifecycle

Since retirement is reversible, name it active: bool, not retired.
Deactivate = append ItemDeactivated → projection sets active = false →
engine rejects aspect appends. Reactivate = ItemActivated → appends allowed again.

---

7. Known Risks (fix before "commercial-grade")

# Risk Fix
1 Missing UNIQUE NULLS NOT DISTINCT Breaks org-scoped concurrency — apply it
2 Cross-stream atomicity (item|base + item|inventory) Document "both or neither"; use one transaction
3 TOCTOU on active-check Check inside the same transaction with FOR UPDATE
4 Auth projection lag For security-critical events (deactivation, role change), read from stream or update synchronously — highest risk
5 principal_id vs (org_id, site_id) Keep identity immutable; separate from membership/scope
6 Secrets in event JSONB Credentials in separate encrypted, access-controlled table
7 Orphan aspects Engine rejects aspect append when no active base row

---

8. Showcase Strategy

What It Proves

Signal Strength
Type-level Rust (newtypes, assoc types, trait bounds, enums-vs-traits) ⭐⭐⭐⭐⭐
API/library design (validating constructors, minimal pub, trait-at-boundary) ⭐⭐⭐⭐⭐
Architectural judgment (CQRS, event sourcing, enforcement-via-projection, versioning split) ⭐⭐⭐⭐⭐
Production discipline (tests, docs, concurrency) ⚠️ Depends on execution

Most Rust showcases are apps. This is a library with a contract — rarer and
exactly what senior reviewers want to see.

Scope to Ship First

1. event-core complete + tested.
2. One domain fully implemented + tested (event-items or event-cms).
3. One examples/ app wiring them.
4. DESIGN.md articulating trade-offs.
5. Polished cargo doc (#![deny(missing_docs)], doctests, # Errors sections).

Tests That Matter (Visible Proof)

· Replay determinism (same events → same state).
· Upcast V1→V2 correctness.
· Inactive entity rejects aspect append.
· Concurrent append collision (unique violation retry).
· Unknown envelope version rejected.

Honest Rating

· Design: 7.5/10 → 9/10 after the four correctness fixes.
· Showcase value: conditional on finishing + testing + docs.
· Incomplete generic core = over-engineering signal.
· Small, complete, tested, documented core + one real domain + DESIGN.md
  = "can design and ship a library."

---

9. One-Line Principles (for prompting)

· Trait at the open boundary; enum for closed sets; struct for leaves.
· Version belongs to the thing that changes shape (payload → type; envelope → core column).
· If not every domain has the concept, it's not a required trait member (no is_retired in core).
· Enforce mechanically checkable things in types; intent/convention goes in docs.
· Base stream is lifecycle authority; entity projection is the fast, enforceable index of the truth.
· Streams are authoritative; projections are derived and rebuildable.
· Same record_id, multiple record_type = independent streams; correlation is the projection's job.
· No cross-stream atomicity without an explicit transaction; active-check must be in the same transaction.
· Auth on a projection needs a synchronous path for security-critical events.
· Ship small + complete + tested + documented; scope down before adding domains.

```
