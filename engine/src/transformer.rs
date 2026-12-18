use crate::{EngineError, Event, EventEnvelope, StreamScope};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UncommittedEvent {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub event_type: String,
    pub event_version: u32,
    pub payload: serde_json::Value,
    pub occurred_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredEvent {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub sequence_number: u64,
    pub event_type: String,
    pub event_version: u32,
    pub payload: serde_json::Value,
    pub occurred_at: OffsetDateTime,
}

impl UncommittedEvent {
    pub fn from_typed<E: Event>(
        event_id: Uuid,
        scope: StreamScope,
        aggregate_type: impl Into<String>,
        aggregate_id: Uuid,
        event: &E,
        occurred_at: OffsetDateTime,
    ) -> Result<Self, serde_json::Error> {
        Ok(Self {
            event_id,
            scope,
            aggregate_type: aggregate_type.into(),
            aggregate_id,
            event_type: event.event_type().to_string(),
            event_version: event.version(),
            payload: serde_json::to_value(event)?,
            occurred_at,
        })
    }
}

impl StoredEvent {
    pub fn to_envelope<E: Event>(&self) -> Result<EventEnvelope<E>, EngineError> {
        Ok(EventEnvelope {
            event_id: self.event_id,
            scope: self.scope,
            aggregate_type: self.aggregate_type.clone(),
            aggregate_id: self.aggregate_id,
            sequence_number: self.sequence_number,
            event: serde_json::from_value(self.payload.clone())?,
            occurred_at: self.occurred_at,
        })
    }
}
