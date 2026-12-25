//! # Command Trait
//!
//! Command shape must be in enum when passed to aggregate
//!
//!

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use time::OffsetDateTime;

pub trait Command: Clone + Send + Sync + 'static + Debug + Serialize + DeserializeOwned {
    fn command_type(&self) -> &'static str;
    fn occurred_at(&self) -> OffsetDateTime;
}
