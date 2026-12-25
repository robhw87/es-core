use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Debug;

use crate::{Aggregate, EventEnvelope};

pub trait Query<A: Aggregate>: Send + Sync {
    fn dispatch(
        &self,
        aggregate_id: &str,
        events: &[EventEnvelope<A>],
    ) -> impl Future<Output = ()> + Send;
}

pub trait View<A: Aggregate>: Debug + Default + Serialize + DeserializeOwned + Send + Sync {
    fn update(&mut self, event: &EventEnvelope<A>);
}
