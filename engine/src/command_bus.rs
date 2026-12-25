use crate::{Aggregate, AggregateContext, EngineError, EventSink, EventStore, Query, StreamScope};
use std::collections::HashMap;

pub struct CommandBus<A, ES, Q>
where
    A: Aggregate,
    ES: EventStore<A>,
    Q: Query<A>,
{
    store: ES,
    queries: Vec<Q>,
    service: A::Services,
}

impl<A, ES, Q> CommandBus<A, ES, Q>
where
    A: Aggregate,
    ES: EventStore<A>,
    Q: Query<A>,
{
    pub fn new(store: ES, queries: Vec<Q>, service: A::Services) -> Self {
        Self {
            store,
            queries,
            service,
        }
    }

    pub fn append_query(mut self, query: Q) -> Self {
        self.queries.push(query);
        self
    }

    pub async fn execute(
        &self,
        aggregate_id: &str,
        scope: StreamScope,
        command: A::Command,
    ) -> Result<(), EngineError<A::Error>> {
        self.execute_with_metadata(aggregate_id, command, scope, HashMap::new())
            .await
    }

    pub async fn execute_with_metadata(
        &self,
        aggregate_id: &str,
        command: A::Command,
        scope: StreamScope,
        metadata: HashMap<String, String>,
    ) -> Result<(), EngineError<A::Error>> {
        let mut aggregate_context = self.store.load_aggregate(scope, aggregate_id).await?;
        let aggregate = aggregate_context.aggregate();
        let sink: EventSink<A> = Default::default();
        aggregate
            .handle(command, &self.service, &sink)
            .await
            .map_err(EngineError::UserError)?;

        let resultant_events = sink.collect().await;
        let committed_events = self
            .store
            .commit(resultant_events, aggregate_context, metadata)
            .await?;

        if committed_events.is_empty() {
            return Ok(());
        }

        let dispatch_events = committed_events.as_slice();
        for processor in &self.queries {
            processor.dispatch(aggregate_id, dispatch_events).await;
        }

        Ok(())
    }
}
