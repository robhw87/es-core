//! # ES-Core Engine
//! The engine provides the event-sourcing mechanism. It knows nothing about specific domains, databases, or HTTP. It exports:
//!
//! - `scope::StreamScope` — the isolation boundary (`Entity` or `EntitySite`)
//! - `events::Event` — the immutable fact contract, with type-level versioning
//! - `envelope::EventEnvelope<E>` — the typed in-memory envelope
//! - `store::StoredEvent` / `UncommittedEvent` — the persisted row forms
//! - `store::EventStore` — `load_stream` / `append_events`
//! - `bus::EventBus` — `publish` / `subscribe`
//! - `AggregateRoot` / `Aggregate` — the consistency boundary
//! - `CommandDispatcher` — load → rehydrate → decide → persist → publish
//! - `Projection` / `Saga` — stream consumers
//! - `ExpectedVersion` — optimistic concurrency

pub mod bus;
pub mod error;
pub mod events;
pub mod scope;
pub mod store;
pub mod transformer;

pub use error::EngineError;
pub use events::{Event, EventEnvelope};
pub use scope::StreamScope;
pub use store::{EventStore, ExpectedVersion, InMemoryEventStore};
pub use transformer::{StoredEvent, UncommittedEvent};

#[cfg(test)]
mod tests {
    // use super::*;

    #[test]
    fn it_works() {
        todo!()
    }
}
