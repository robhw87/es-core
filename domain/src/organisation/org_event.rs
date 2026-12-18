use super::{OrgBase, OrgContract, OrgError};
use crate::records::RecordEvent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgEvent {
    Registered(OrgCtx),
    ContractCreated(OrgCtx),
    ContactUpdated(OrgCtx),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgCtx {
    Base(OrgBase),
    Contract(OrgContract),
}

impl RecordEvent for OrgEvent {
    type Ctx = OrgCtx;
    type Error = OrgError;
    fn event_type(&self) -> &'static str {
        match self {
            OrgEvent::Registered(_) => "org.registered",
            OrgEvent::ContractCreated(_) => "org.contract_created",
            OrgEvent::ContactUpdated(_) => "org.contract_updated",
        }
    }
}
