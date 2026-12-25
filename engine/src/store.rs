use std::collections::HashMap;
use std::future::Future;

use crate::{Aggregate, EngineError, EventEnvelope, StreamScope};

pub trait EventStore<A>: Send + Sync
where
    A: Aggregate,
{
    type AC: AggregateContext<A>;

    fn load_events(
        &self,
        aggregate_id: &str,
    ) -> impl Future<Output = Result<Vec<EventEnvelope<A>>, EngineError<A::Error>>> + Send;
    fn load_aggregate(
        &self,
        scope: StreamScope,
        aggregate_id: &str,
    ) -> impl Future<Output = Result<Self::AC, EngineError<A::Error>>> + Send;
    fn commit(
        &self,
        events: Vec<A::Event>,
        context: Self::AC,
        metadata: HashMap<String, String>,
    ) -> impl Future<Output = Result<Vec<EventEnvelope<A>>, EngineError<A::Error>>> + Send;
}

pub trait AggregateContext<A>
where
    A: Aggregate,
{
    fn aggregate(&mut self) -> &mut A;
}
