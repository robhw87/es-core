use super::RecordCtx;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use time::OffsetDateTime;

pub trait RecordEvent: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug {
    type Ctx: RecordCtx;
    type Error: std::error::Error + Send + Sync + 'static;

    fn event_type(&self) -> &'static str;
    fn occurred_at(&self) -> OffsetDateTime;
}
