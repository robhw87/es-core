use super::{Record, RecordEvent};
use std::fmt::Debug;

pub trait RecordCommand: Clone + Send + Sync + Debug {
    type Event: RecordEvent;
    type State: Record<Event = Self::Event>;
    type Error: std::error::Error + Send + Sync + 'static;

    fn handle(&self, state: &Self::State) -> Result<Vec<Self::Event>, Self::Error>;
}
