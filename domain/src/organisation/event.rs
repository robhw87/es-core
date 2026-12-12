use super::{OrgsBase, OrgsContract};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::records::RecordEvent;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgsEvent {
    New(OrgsBase),
    CreateContract(OrgsContract),
    UpdateContract(OrgsContract),
}

impl RecordEvent for OrgsEvent {
    fn event_type(&self) -> &'static str {
        match self {
            OrgsEvent::New(_) => "organisation.new",
            OrgsEvent::CreateContract(_) => "organisation.create_contract",
            OrgsEvent::UpdateContract(_) => "organisation.update_contract",
        }
    }

    fn event_version(&self) -> u32 {
        match self {
            OrgsEvent::New(e) => e.version,
            OrgsEvent::CreateContract(e) => e.version,
            OrgsEvent::UpdateContract(_e) => e.version,
        }
    }

    fn occurred_at(&self) -> OffsetDateTime {
        todo!()
        //match self {
        //    OrgsEvent::New(e) => e.occurred_at,
        //    OrgsEvent::Update(e) => e.occurred_at,
        //}
    }
}

fn event_version(&self, version: u32) -> RecordCtx {
    match self {
        OrgsEvent::New(e) => match version {
            1 => OrgsBaseV1,
            2 => OrgsBaseV2,
        },
        OrgsEvent::CreateContract(e) => e.version,
        OrgsEvent::UpdateContract(_e) => e.version,
    }
}
