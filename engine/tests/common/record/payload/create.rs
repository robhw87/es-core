use engine::PayloadContext;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub enum RecordCreate {
    V1(RecordCreateV1),
}

impl PayloadContext for RecordCreate {
    fn version(&self) -> u32 {
        match self {
            Self::V1(_) => 1,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordCreateV1 {
    pub record_code: String,
    // no created_at — the envelope's occurred_at owns the time
}

impl RecordCreateV1 {
    pub fn new(record_code: String) -> Self {
        Self { record_code }
    }
}
