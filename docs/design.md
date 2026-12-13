Summary: Event-Sourcing Core Engine — Design Decisions

🎯 Project Goal

Build a domain-agnostic event-sourcing core library in Rust, used as the foundation for a commercial multi-tenant ERP for SMEs. The core is a reusable contract; ERP domains (orgs, sites, items, CMS) build on top. Also serves as a Rust-skills showcase.

---

🏗️ Architecture

Crate Structure

· event-core — engine only: traits, RecordType, AggregateRef (stream key), TenantId/OrgId/SiteId/PrincipalId types, store traits, entity-projection trait. Knows no domains.
· event-orgs, event-sites, event-items, event-cms — domains built on core.
· examples/ — one wired end-to-end app.

Layer Ownership

Concern Owner
Envelope (columns), tenancy keys, principal Core (infrastructure contract)
Payload (data), payload versioning Domains (type-encoded)
Organisation, Site, Item aggregates Domains (not core — they have lifecycles/events)

---

🔑 Core Type Model

· record_id (UUID) = global entity identity (e.g. one item).
· record_type = "domain|subdomain" string, e.g. item|base, item|inventory.
· (record_type, record_id) = stream identity. Same record_id in multiple record_types = multiple independent streams (aggregate-per-aspect).
· AggregateRef = (org_id, site_id, record_type, record_id) — the stream key (name TBD; avoid "StreamKey").
· site_id = NULL = org-scoped stream (org contract only).
· RecordType = newtype with private field + validating constructor (normalizes case/whitespace). No core enum for domains (open-world). Optional downstream registry rejects unknown types at runtime.

Versioning (Two Separate Axes)

· Envelope version (envelope_version) — core-stamped, versions the event envelope. Hard error on unknown.
· Payload version — type-encoded in domain (OrgsBase::V1 | V2), upcast in apply. Never a bare u32 in the trait.

---

🧩 Core Traits (shape)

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
    fn record_type() -> RecordType;   // static assoc fn
    fn apply(&mut self, event: &Self::Event);   // infallible; upcast inside
}

pub trait Command: Clone + Send + Sync + Debug {
    type Event: RecordEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    fn handle(&self, state: &impl RecordState) -> Result<Vec<Self::Event>, Self::Error>;
}
```

Key Trait Decisions

· No is_retired on RecordEvent or Record. Retirement is domain state (active: bool field, reversible). Engine checks it via the entity projection.
· Version lives in the payload type, not the trait. RecordEvent has no event_version.
· Command is separate from Event and Record. Commands encode intent (RegisterOrg, CreateContract — one struct per operation, or a dedicated command enum whose variants name the operation). Events = facts. Context/payload = data.
· No trait on V1/V2 — versions are a closed set (enum); traits are for open sets (domain boundary).
· Command::handle returns Vec<Event> — supports zero/many events and rejection before append.

---

🗄️ Event Store Schema (Postgres)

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
        UNIQUE NULLS NOT DISTINCT (org_id, site_id, record_type, record_id, sequence_number),  -- ⚠️ critical
    CONSTRAINT record_type_format CHECK (record_type ~ '^[^|]+\|[^|]+$'),
    CONSTRAINT event_type_not_empty CHECK (event_type != ''),
    CONSTRAINT envelope_version_positive CHECK (envelope_version >= 1)
);

CREATE INDEX main_stream_idx ON esc.main (org_id, site_id, record_type, record_id, sequence_number);
CREATE INDEX main_occurred_idx ON esc.main (org_id, occurred_at);
```

Critical fixes applied:

· UNIQUE NULLS NOT DISTINCT — without it, org-scoped streams (site_id NULL) have broken optimistic concurrency.
· metadata NOT NULL — DEFAULT alone permits explicit nulls.
· envelope_version = envelope only; core-stamped, validated on append.
· Per-stream sequence_number + retry-on-unique-violation = append algorithm (document in store trait).

---

📦 Entity Projection (Base-as-Root)

Each domain has one base projection table, named {domain}_base (e.g. items_base, organisations_base, sites_base). No generic esc.entity.

Rules:

1. Written only by that domain's {domain}|base stream's apply.
2. Carries base domain fields + active flag (reversible).
3. Serves as FK target for that domain's aspects (record_id references it).
4. Engine reads it (same transaction, SELECT … FOR UPDATE) to reject aspect appends when active = false.

Why it exists:

· FK target aspects need (streams aren't FK-able, rows are).
· Centralized O(1) active-check (vs replaying base stream per append).
· Enforces "base must exist" structurally.
· Join key for cross-aspect projections.
· Cheap to rebuild from base events (derived, not authoritative).

Invariant: entity exists + active → aspects may append. Base creates the row; aspects only read it.

---

⚠️ Known Risks (must fix before "commercial-grade")

1. UNIQUE NULLS NOT DISTINCT — org-scoped concurrency bug if missing.
2. Cross-stream atomicity — item|base + item|inventory in one transaction; document "both or neither."
3. TOCTOU on active-check — check must be inside the same transaction with FOR UPDATE, or concurrent deactivation races.
4. Auth projection lag — users-as-projection for auth: eventual consistency = deactivated user can still authenticate. For security-critical events (deactivation, role change), read from stream or update synchronously. Highest-risk item.
5. principal_id immutable — separate identity from (org_id, site_id) membership/scope.
6. No secrets in event JSONB — credentials in separate encrypted, access-controlled table.
7. Orphan aspects — engine rejects aspect append when no active base row.

---

🎯 Showcase Strategy

What it proves: type-level Rust (newtypes, associated types, trait bounds, enums-vs-traits), API/library design (validating constructors, minimal pub, trait-at-boundary), architectural judgment (CQRS, event sourcing, enforcement-via-projection, versioning split).

Scope to ship first:

1. event-core complete + tested.
2. One domain fully implemented + tested (event-items or event-cms).
3. One examples/ app wiring them.
4. DESIGN.md articulating trade-offs.
5. cargo doc polished (#![deny(missing_docs)], doctests, # Errors sections).

Tests that matter (visible proof):

· Replay determinism (same events → same state).
· Upcast V1→V2 correctness.
· Inactive entity rejects aspect append.
· Concurrent append collision (unique violation retry).
· Unknown envelope version rejected.

Honest rating: Design 7.5/10 → 9/10 after the four correctness fixes. Showcase value conditional on finishing + testing + docs. Incomplete generic core = over-engineering signal. Small, complete, tested, documented core + one real domain + DESIGN.md = "can design and ship a library."

---

📌 One-Line Principles (for prompting)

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