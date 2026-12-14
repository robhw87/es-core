use super::{RecordError, RecordId, RecordKey, RecordType};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredEvent {
    pub sequence_number: u64,
    pub record_type: RecordType,
    pub record_id: RecordId,
    pub event_type: String,
    pub envelope_version: u32,
    pub occurred_at: OffsetDateTime,
    pub payload: serde_json::Value,
    pub metadata: serde_json::Value,
    pub created_at: OffsetDateTime,
}

pub trait EventStore {
    fn load(&self, agg: &RecordKey) -> Result<Vec<StoredEvent>, RecordError>;
    fn append(
        &self,
        agg: &RecordKey,
        expected_seq: u64,
        events: &[impl Serialize],
    ) -> Result<(), RecordError>;
}
