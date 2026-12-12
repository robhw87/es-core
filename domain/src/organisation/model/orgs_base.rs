use crate::records::{RecordCtx, RecordType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsBase {
    pub rec_type: RecordType,
    pub rec_ctx: RecordCtx<OrgsBasePayload, OrgsBaseMetadata>,
}

impl OrgsBase {}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsBasePayload {}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OrgsBaseMetadata {}
