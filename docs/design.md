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