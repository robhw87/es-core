use super::{Record, RecordEvent};
use std::fmt::Debug;

pub trait Commands: Clone + Send + Sync + Debug {
    type Event: Events;
    type State: Aggregate<Event = Self::Event>;
    type Error: std::error::Error + Send + Sync + 'static;

    fn handle(&self, state: &Self::State) -> Result<Vec<Self::Event>, Self::Error>;
}
