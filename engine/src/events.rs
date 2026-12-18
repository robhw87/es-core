use crate::StreamScope;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use time::OffsetDateTime;
use uuid::Uuid;

pub trait Event: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug {
    type Ctx: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug;
    fn event_type(&self) -> &'static str;
    fn version(&self) -> u32;
    fn payload(&self) -> &Self::Ctx;
}

pub struct EventEnvelope<E: Event> {
    pub event_id: Uuid,
    pub scope: StreamScope,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub sequence_number: u64,
    pub event: E,
    pub occurred_at: OffsetDateTime,
}

impl<E: Event> EventEnvelope<E> {
    pub fn event_type(&self) -> &'static str {
        self.event.event_type()
    }
    pub fn event_version(&self) -> u32 {
        self.event.version()
    }
    pub fn payload(&self) -> &E::Ctx {
        self.event.payload()
    }
}
