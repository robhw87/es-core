use crate::records::{RecordType, Record}
use serde::{Deserialize, Serialize};

use super::{OrgBase, OrgContract, OrgCtx, OrgEvent};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum OrgStatus {
    #[default]
    Active,
    Suspended,
    Cancelled,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrgRecord {
    pub name: Option<String>,
    pub max_users: Option<u32>,
    pub max_sites: Option<u32>,
    pub status: OrgStatus,
}

impl Record for OrgRecord {
    type Event = OrgEvent;

    fn record_type() -> RecordType {
        RecordType::new("organisation", "base").unwrap()
    }

    fn apply(&mut self, event: &OrgEvent) {
        match event {
            OrgEvent::BaseUpdated(OrgCtx::Base(OrgBase::V1(b))) => {
                self.name = Some(b.name.clone());
                self.status = OrgStatus::Active;
            }
            OrgEvent::ContractUpdated(OrgCtx::Contract(OrgContract::V1(c))) => {
                self.max_users = Some(c.max_users);
                self.max_sites = Some(c.max_sites);
            }
            _ => {}
        }
    }
}
