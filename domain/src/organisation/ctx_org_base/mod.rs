use serde::{Deserialize, Serialize};
pub mod v1;
pub use v1::OrgBaseV1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrgBase {
    V1(OrgBaseV1),
}
