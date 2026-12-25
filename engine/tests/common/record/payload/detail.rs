use engine::PayloadContext;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub enum RecordDetail {
    V1(RecordDetailV1),
    V2(RecordDetailV2),
}
impl PayloadContext for RecordDetail {
    fn version(&self) -> u32 {
        match self {
            Self::V1(_) => 1,
            Self::V2(_) => 2,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct RecordDetailV1 {
    pub record_desc: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct RecordDetailV2 {
    pub record_desc: String,
    pub record_status: String,
}
