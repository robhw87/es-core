use super::{OrgsBase, OrgsContract, OrgsError, OrgsEvent};
use crate::records::RecordCommand;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrgsCommand {
    Registration,
    CreateOrgContract,
    UpdateOrgContract,
}
impl OrgsCommand {
    fn handle_registration() {
        todo!()
    }
    pub fn handle_create_contract() {
        todo!()
    }
    pub fn handle_update_contract() {
        todo!()
    }
}
impl RecordCommand for OrgsCommand {
    type Event = OrgsEvent;
    type Error = OrgsError;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error> {
        match self {
            OrgsCommand::Registration => Self::handle_registration(),
            OrgsCommand::CreateOrgContract => Self::handle_create_contract(),
            OrgsCommand::UpdateOrgContract => Self::handle_update_contract(),
        }
    }
}

// pub enum OrgsCommand {
//     Register(OrgsBase),
//     CreateContract(OrgsContract),
//     UpdateContract(OrgsContract),
// }
//
// impl Command for OrgsCommand {
//     type Event = OrgsEvent;
//     type Error = OrgCommandError;
//     fn handle(&self, state: &impl RecordState) -> Result<Vec<OrgsEvent>, Self::Error> {
//         if state.is_retired() {
//             return Err(OrgCommandError::Retired);
//         }
//         match self {
//             OrgsCommand::Register(b) => Ok(vec![OrgsEvent::Register(OrgsCtx::Base(b.clone()))]),
//             OrgsCommand::CreateContract(c) => Ok(vec![OrgsEvent::CreateContract(
//                 OrgsCtx::Contract(c.clone()),
//             )]),
//             OrgsCommand::UpdateContract(c) => Ok(vec![OrgsEvent::UpdateContract(
//                 OrgsCtx::Contract(c.clone()),
//             )]),
//         }
//     }
// }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrgsRegister(OrgsBase);

impl RecordCommand for OrgsRegister {
    type Event = OrgsEvent;
    type Error = OrgsError;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error> {
        todo!()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrgContract(OrgsContract);

impl RecordCommand for CreateOrgContract {
    type Event = OrgsEvent;
    type Error = OrgsError;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error> {
        todo!()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateOrgContract(OrgsContract);

impl RecordCommand for UpdateOrgContract {
    type Event = OrgsEvent;
    type Error = OrgsError;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error> {
        todo!()
    }
}
