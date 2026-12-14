use super::{OrgsBase, OrgsContract, OrgsError};
use crate::records::RecordEvent;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgsEvent {
    Registered(OrgsCtx),
    ContractCreated(OrgsCtx),
    ContactUpdated(OrgsCtx),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgsCtx {
    Base(OrgsBase),
    Contract(OrgsContract),
}

impl RecordEvent for OrgsEvent {
    type Ctx = OrgsCtx;
    type Error = OrgsError;
    fn event_type(&self) -> &'static str {
        match self {
            OrgsEvent::Registered(_) => "orgs.registered",
            OrgsEvent::ContractCreated(_) => "orgs.contract_created",
            OrgsEvent::ContactUpdated(_) => "orgs.contract_updated",
        }
    }

    fn occurred_at(&self) -> OffsetDateTime {
        todo!()
    }
}
