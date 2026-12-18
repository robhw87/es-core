use crate::{EngineError, StoredEvent, StreamScope, UncommittedEvent};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpectedVersion {
    Any,
    Exact(u64),
}

impl ExpectedVersion {
    pub fn matches(self, actual: u64) -> bool {
        match self {
            ExpectedVersion::Any => true,
            ExpectedVersion::Exact(v) => v == actual,
        }
    }
}
pub trait EventStore {
    fn load_stream(
        &self,
        scope: StreamScope,
        aggregate_id: Uuid,
    ) -> Result<Vec<StoredEvent>, EngineError>;

    fn append_events(
        &self,
        scope: StreamScope,
        aggregate_id: Uuid,
        events: Vec<UncommittedEvent>,
        expected: ExpectedVersion,
    ) -> Result<Vec<StoredEvent>, EngineError>;
}

// Implementation of Event Store but in memory
pub struct InMemoryEventStore {
    streams: Mutex<HashMap<(StreamScope, Uuid), Vec<StoredEvent>>>,
}

impl Default for InMemoryEventStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryEventStore {
    pub fn new() -> Self {
        Self {
            streams: Mutex::new(HashMap::new()),
        }
    }
}

impl EventStore for InMemoryEventStore {
    fn load_stream(
        &self,
        scope: StreamScope,
        aggregate_id: Uuid,
    ) -> Result<Vec<StoredEvent>, EngineError> {
        let streams = self.streams.lock().unwrap();
        Ok(streams
            .get(&(scope, aggregate_id))
            .cloned()
            .unwrap_or_default())
    }

    fn append_events(
        &self,
        scope: StreamScope,
        aggregate_id: Uuid,
        events: Vec<UncommittedEvent>,
        expected: ExpectedVersion,
    ) -> Result<Vec<StoredEvent>, EngineError> {
        let mut streams = self.streams.lock().unwrap();
        let stream = streams.entry((scope, aggregate_id)).or_default();

        let actual = stream.last().map(|e| e.sequence_number).unwrap_or(0);

        if !expected.matches(actual) {
            return Err(EngineError::ConcurrencyConflict {
                expected: match expected {
                    ExpectedVersion::Exact(n) => n,
                    ExpectedVersion::Any => actual,
                },
                actual,
            });
        }

        let mut committed = Vec::with_capacity(events.len());

        for (seq, event) in events.iter().enumerate() {
            if event.scope != scope || event.aggregate_id != aggregate_id {
                return Err(EngineError::InvalidAppend(
                    "event scope/aggregate_id does not match append target".to_string(),
                ));
            }
            let stored = StoredEvent {
                event_id: event.event_id,
                scope: event.scope,
                aggregate_type: event.aggregate_type.clone(),
                aggregate_id: event.aggregate_id,
                sequence_number: seq as u64,
                event_type: event.event_type.clone(),
                event_version: event.event_version,
                payload: event.payload.clone(),
                occurred_at: event.occurred_at,
            };
            committed.push(stored.clone());
            stream.push(stored);
        }

        Ok(committed)
    }
}
