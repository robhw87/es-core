use super::{OrgBase, OrgContract, OrgError, OrgEvent};
use crate::records::RecordCommand;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgCommand {
    Registration,
    CreateOrgContract,
    UpdateOrgContract,
}

impl RecordCommand for OrgCommand {
    type Event = OrgEvent;
    type Error = OrgError;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error> {
        match self {
            OrgCommand::Registration => Self::handle_registration(),
            OrgCommand::CreateOrgContract => Self::handle_create_contract(),
            OrgCommand::UpdateOrgContract => Self::handle_update_contract(),
        }
    }
}
