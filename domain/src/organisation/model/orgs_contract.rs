use crate::records::RecordType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsContract<P, M> {
    pub rec_type: RecordType,
    pub version: u32,
    pub payload: P,
    pub metadata: M,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsContractPayload {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsContractMetadata {}
