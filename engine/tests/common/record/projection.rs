use std::collections::HashMap;
use uuid::Uuid;

use engine::{EventEnvelope, EventWrapper, Projection, ProjectionStrategy, StreamScope};

use super::{ItemAdjustContext, ItemCreateContext, ItemPayload};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReadModel {
    pub item_number: String,
    pub item_desc: String,
    pub stock: i64,
}

#[derive(Default)]
pub struct ItemProjection {
    store: HashMap<(StreamScope, Uuid), ItemReadModel>,
}

impl ItemProjection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, scope: StreamScope, id: Uuid) -> Option<&ItemReadModel> {
        self.store.get(&(scope, id))
    }

    pub fn list(&self, scope: StreamScope) -> Vec<ItemReadModel> {
        self.store
            .iter()
            .filter(|((s, _), _)| *s == scope)
            .map(|(_, v)| v.clone())
            .collect()
    }
}

impl Projection for ItemProjection {
    type Ev = EventWrapper<ItemPayload>;

    fn strategy() -> ProjectionStrategy {
        ProjectionStrategy::Rebuild
    }

    fn apply(&mut self, envelope: &EventEnvelope<Self::Ev>) {
        let scope = envelope.scope;
        let id = envelope.aggregate_id;

        match envelope.event.payload.clone().upcast_to_current() {
            ItemPayload::Create(c) => match c {
                ItemCreateContext::V1(v) => {
                    self.store.insert(
                        (scope, id),
                        ItemReadModel {
                            item_number: v.item_number,
                            item_desc: v.item_desc,
                            stock: 0,
                        },
                    );
                }
            },
            ItemPayload::Adjust(c) => {
                let delta = match c {
                    ItemAdjustContext::V1(v) => v.delta,
                    ItemAdjustContext::V2(v) => v.delta,
                };
                if let Some(rm) = self.store.get_mut(&(scope, id)) {
                    rm.stock += delta;
                }
            }
        }
    }
}
