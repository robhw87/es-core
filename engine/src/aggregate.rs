use std::future::Future;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Event;
use crate::event_sink::EventSink;

pub trait Aggregate: Default + Serialize + DeserializeOwned + Sync + Send {
    const TYPE: &'static str;
    type Command;
    type Event: Event;
    type Error: std::error::Error;
    type Services: Send + Sync;
    fn handle(
        &mut self,
        command: Self::Command,
        service: &Self::Services,
        sink: &EventSink<Self>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
    fn apply(&mut self, event: Self::Event);
}
