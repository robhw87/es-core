use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordCtx<P, M> {
    pub version: u32,
    pub payload: P,
    pub metadata: M,
}
