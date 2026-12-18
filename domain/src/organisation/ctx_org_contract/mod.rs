use serde::{Deserialize, Serialize};
pub mod v1;
pub use v1::OrgContractV1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrgContract {
    V1(OrgContractV1),
}
