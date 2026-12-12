use crate::utility::Identity;

use super::{Entity, RecordType};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecordKey {
    entity: Entity,
    record_type: RecordType,
    record_id: Identity,
}

impl RecordKey {
    pub fn new(entity: Entity, record_type: RecordType, record_id: Identity) -> Self {
        Self {
            entity,
            record_type,
            record_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedVersion {
    NoStream,
    Exact(u64),
    Any,
}

impl ExpectedVersion {
    pub fn requires_current(&self) -> bool {
        todo!();
    }
}
