# es-core — Engine

> **Status: early development.** Everything here can still change.

## What the Engine Is

The engine provides the event-sourcing mechanism. It knows nothing about specific domains, databases, or HTTP. It exports:

- `StreamScope` — the isolation boundary (`Entity` or `EntitySite`)
- `Event` — the immutable fact contract, with type-level versioning
- `EventEnvelope<E>` — the typed in-memory envelope
- `StoredEvent` / `UncommittedEvent` — the persisted row forms (part of transformer)
- `ExpectedVersion` — optimistic concurrency
- `EventStore` — `load_stream` / `append_events`
- `EventBus` — `publish` / `subscribe`
- `AggregateRoot` / `Aggregate` — the consistency boundary
- `CommandDispatcher` — load → rehydrate → decide → persist → publish
- `Projection` / `Saga` — stream consumers

---

## Engine Flow

### 1. Scope → table

```rust
pub enum StreamScope {
    Entity { entity_id: Uuid },
    EntitySite { entity_id: Uuid, site_id: Uuid },
}

impl StreamScope {
    pub fn table_name(&self) -> &'static str {
        match self {
            StreamScope::Entity { .. } => "entity_events",
            StreamScope::EntitySite { .. } => "site_events",
        }
    }
}
```

The scope chooses the table and carries the identity. There is no site-only variant.

### 2. Event → versioned context

```rust
pub trait Event: Clone + core::fmt::Debug + Send + Sync + 'static {
    fn event_type(&self) -> &'static str;
    fn version(&self) -> u32;
}
```

The event type is a versioned enum whose variants hold the payload:

```rust
pub enum ItemCreatedContext {
    V1(ItemCreatedV1),
    V2(ItemCreatedV2),
}

impl ItemCreatedContext {
    pub fn version(&self) -> u32 {
        match self { Self::V1(_) => 1, Self::V2(_) => 2 }
    }
    pub fn upcast_to_current(self) -> ItemCreatedV2 {
        match self {
            Self::V1(v1) => ItemCreatedV2::upcast_from_v1(v1),
            Self::V2(v2) => v2,
        }
    }
}

pub enum InventoryEvent {
    ItemCreated(ItemCreatedContext),
    StockAdjusted(StockAdjustedContext),
}
```

The variant is the version and the payload. Upcasting is typed. `occurred_at` is not on the event.

### 3. Envelope

```rust
pub struct EventEnvelope<E: Event> {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub record_type: String,
    pub record_id: Uuid,
    pub sequence_number: u64,
    pub event: E,
    pub occurred_at: DateTime<Utc>,
}
```

`event_type` and `event_version` are derived from `event`, not duplicated here.

### 4. Store

```rust
pub struct StoredEvent {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub record_type: String,
    pub record_id: Uuid,
    pub sequence_number: u64,
    pub event_type: String,
    pub event_version: u32,
    pub payload: serde_json::Value,
    pub occurred_at: DateTime<Utc>,
}

pub struct UncommittedEvent {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub record_type: String,
    pub record_id: Uuid,
    pub event_type: String,
    pub event_version: u32,
    pub payload: serde_json::Value,
    pub occurred_at: DateTime<Utc>,
}

pub trait EventStore {
    fn load_stream(&self, scope: StreamScope, record_id: Uuid) -> Result<Vec<StoredEvent>, EventStoreError>;
    fn append_events(
        &self,
        scope: StreamScope,
        record_id: Uuid,
        events: Vec<UncommittedEvent>,
        expected: ExpectedVersion,
    ) -> Result<Vec<StoredEvent>, EventStoreError>;
}
```

`StoredEvent` keeps `event_type` / `event_version` as queryable columns. `UncommittedEvent` is the append form.

### 5. Aggregate

```rust
pub trait AggregateRoot {
    type Id: Clone + Eq + core::hash::Hash + core::fmt::Debug;
    fn id(&self) -> &Self::Id;
    fn version(&self) -> u64;
}

pub trait Aggregate: AggregateRoot {
    type Command: Clone + core::fmt::Debug;
    type Event: Clone + core::fmt::Debug;
    type Error: core::fmt::Debug;
    fn apply(&mut self, event: &Self::Event);
    fn handle(&self, command: &Self::Command) -> Result<Vec<Self::Event>, Self::Error>;
}
```

`handle` is pure (no mutation). `apply` is deterministic (no failure). Version increments in `apply`.

### 6. Dispatcher flow

```
dispatch(scope, record_id, record_type, command, make_aggregate):

  1. load_stream(scope, record_id) → Vec<StoredEvent>
  2. validate stream (scope matches, record_id matches, monotonic sequence numbers)
  3. expected = ExpectedVersion::Exact(last_sequence)
  4. aggregate = make_aggregate(scope, record_id)
     for each stored event (sorted):
         event = deserialize variant, upcast_to_current
         aggregate.apply(&event)
  5. decided = aggregate.handle(&command)
     if empty → return []
  6. uncommitted = for each decided event:
         UncommittedEvent::from_typed(event_id, scope, record_type, record_id, event)
  7. committed = append_events(scope, record_id, uncommitted, expected)
  8. for each committed: bus.publish(Envelope::from_stored(stored))
  9. return committed
```

`ExpectedVersion::Exact` is the optimistic concurrency check, backed by the store's `UNIQUE (scope key, record_id, sequence_number)`.

### 7. Consumers

```rust
pub trait Projection {
    fn apply_envelope(&mut self, envelope: &EventEnvelope<...>) -> Result<(), ProjectionError>;
}

pub trait Saga {
    fn correlate(envelope: &EventEnvelope<...>) -> Option<String>;
    fn saga_id(scope: StreamScope, correlation: &str) -> Uuid;
    fn initial_state(scope: StreamScope, correlation: &str) -> Self::State;
    fn apply(state: &mut Self::State, event: &Self::SagaEvent);
    fn react(state: &Self::State, scope: StreamScope, correlation: &str, envelope: &EventEnvelope<...>) -> Vec<SagaAction>;
}
```

Projections and sagas are peers — both consume the event stream; projections build read models, sagas issue commands through the dispatcher.

---

## How a Domain Uses the Engine

The domain implements the engine traits and nothing else. It imports only `engine`.

### Step 1 — define the aggregate

```rust
pub struct InventoryItem {
    id: InventoryItemId,
    entity_id: Option<EntityId>,
    site_id: Option<SiteId>,
    name: String,
    stock: i64,
    version: u64,
    created: bool,
}

impl AggregateRoot for InventoryItem {
    type Id = InventoryItemId;
    fn id(&self) -> &Self::Id { &self.id }
    fn version(&self) -> u64 { self.version }
}
```

### Step 2 — define commands and the versioned event contexts

```rust
pub struct CreateItem {
    pub entity_id: EntityId,
    pub site_id: SiteId,
    pub record_id: InventoryItemId,
    pub name: String,
    pub occurred_at: DateTime<Utc>,
}

pub struct AdjustStock {
    pub entity_id: EntityId,
    pub site_id: SiteId,
    pub record_id: InventoryItemId,
    pub delta: i64,
    pub occurred_at: DateTime<Utc>,
}

pub enum InventoryCommand {
    CreateItem(CreateItem),
    AdjustStock(AdjustStock),
}

pub enum InventoryEvent {
    ItemCreated(ItemCreatedContext),
    StockAdjusted(StockAdjustedContext),
}

pub enum ItemCreatedContext {
    V1(ItemCreatedV1),
}

pub struct ItemCreatedV1 {
    pub item_id: InventoryItemId,
    pub name: String,
}

pub enum StockAdjustedContext {
    V1(StockAdjustedV1),
}

pub struct StockAdjustedV1 {
    pub item_id: InventoryItemId,
    pub delta: i64,
}

impl Event for InventoryEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::ItemCreated(_) => "inventory.item.created",
            Self::StockAdjusted(_) => "inventory.item.stock_adjusted",
        }
    }
    fn version(&self) -> u32 {
        match self {
            Self::ItemCreated(c) => c.version(),
            Self::StockAdjusted(c) => c.version(),
        }
    }
}
```

### Step 3 — implement `Aggregate`

```rust
impl Aggregate for InventoryItem {
    type Command = InventoryCommand;
    type Event = InventoryEvent;
    type Error = DomainError;

    fn apply(&mut self, event: &Self::Event) {
        match event {
            InventoryEvent::ItemCreated(c) => {
                let v = c.clone().upcast_to_current();
                self.name = v.name;
                self.stock = 0;
                self.created = true;
            }
            InventoryEvent::StockAdjusted(c) => {
                let v = c.clone().upcast_to_current();
                self.stock += v.delta;
            }
        }
        self.version += 1;
    }

    fn handle(&self, command: &Self::Command) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            InventoryCommand::CreateItem(cmd) => self.handle_create(cmd),
            InventoryCommand::AdjustStock(cmd) => self.handle_adjust(cmd),
        }
    }
}
```

`apply` upcasts to the current variant before applying. `handle` validates and returns events — no mutation.

### Step 4 — construct the scope and dispatch

```rust
let scope = StreamScope::EntitySite {
    entity_id: cmd.entity_id.0,
    site_id: cmd.site_id.0,
};

let committed = dispatcher.dispatch::<InventoryItem>(
    scope,
    cmd.record_id.0,
    "inventory.item",
    InventoryCommand::AdjustStock(cmd),
    |_scope, record_id| InventoryItem::empty(InventoryItemId::new(record_id)),
)?;
```

The closure `make_aggregate` constructs the empty aggregate from `(scope, record_id)`; the dispatcher loads the stream and replays it into that aggregate.

### Step 5 — read side

```rust
impl Projection for InventoryStockProjection {
    fn apply_envelope(&mut self, envelope: &EventEnvelope<InventoryEvent>) -> Result<(), ProjectionError> {
        match &envelope.event {
            InventoryEvent::ItemCreated(c) => {
                let v = c.clone().upcast_to_current();
                self.store.put(envelope.scope, v.item_id, InventoryReadModel { name: v.name, stock: 0 });
            }
            InventoryEvent::StockAdjusted(c) => {
                let v = c.clone().upcast_to_current();
                self.store.adjust_stock(envelope.scope, v.item_id, v.delta);
            }
        }
        Ok(())
    }
}
```

Queries read the projection; they never replay the stream.

---

## Rules for Domain Authors

1. **Import only `engine`** — no engine internals, no adapters, no app.
2. **The aggregate has no IO** — no network, no database, no clock. Time comes from the command (envelope); state comes from events.
3. **`handle` never mutates; `apply` never fails** — both deterministic.
4. **The event is the domain fact** — no `occurred_at` in event payloads; if a domain needs a time inside `apply`, it is a payload field.
5. **Version events as enum variants holding the payload** — the variant is the version and the shape; upcast in `apply`.
6. **Scope is chosen at the boundary** — `Entity` for the organization's own streams, `EntitySite` for operational streams. Site-only is not a scope.
7. **Read models are projections** — consume envelopes, never the stream directly; queries hit the projection.
