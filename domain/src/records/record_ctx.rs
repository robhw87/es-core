use serde::{Deserialize, Serialize};
use std::fmt::Debug;

pub trait RecordCtx: Clone + Send + Sync + Serialize + for<'de> Deserialize<'de> + Debug {
    fn upcast(self) -> Self;
    fn schema_version(&self) -> u32;
}
