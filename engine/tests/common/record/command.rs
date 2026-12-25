use engine::StreamScope;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecordCommand {
    Register(CreateRecord),
    AddDetail(DetailRecord),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateRecord {
    pub record_id: Uuid,
    pub record_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailRecord {
    pub record_id: Uuid,
    pub record_code: String,
    pub record_desc: String,
    pub occurred_at: OffsetDateTime,
}

impl RecordCommand {
    fn scope() -> StreamScope;
}
