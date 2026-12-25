use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use engine::{BusEnvelope, Saga, SagaAction, StreamScope};

use super::AdjustStock;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ItemSagaState {
    pub item_id: Option<Uuid>,
    pub initial_stock_applied: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemSagaEvent {
    StockInitRequested { item_id: Uuid, delta: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemCorrelation(pub Uuid);

pub struct ItemSaga;

impl Saga for ItemSaga {
    type State = ItemSagaState;
    type SagaEvent = ItemSagaEvent;
    type CorrelationId = ItemCorrelation;

    fn saga_type() -> &'static str {
        "saga.item"
    }

    fn correlate(envelope: &BusEnvelope) -> Option<Self::CorrelationId> {
        if envelope.0.event_type == "create" {
            Some(ItemCorrelation(envelope.0.aggregate_id))
        } else {
            None
        }
    }

    fn saga_id(_scope: StreamScope, correlation: &Self::CorrelationId) -> Uuid {
        correlation.0
    }

    fn initial_state(_scope: StreamScope, correlation: &Self::CorrelationId) -> Self::State {
        Self::State {
            item_id: Some(correlation.0),
            initial_stock_applied: false,
        }
    }

    fn apply(state: &mut Self::State, event: &Self::SagaEvent) {
        match event {
            ItemSagaEvent::StockInitRequested { item_id, .. } => {
                state.item_id = Some(*item_id);
                state.initial_stock_applied = true;
            }
        }
    }

    fn react(
        state: &Self::State,
        scope: StreamScope,
        correlation: &Self::CorrelationId,
        _incoming: &BusEnvelope,
    ) -> Vec<SagaAction> {
        if state.initial_stock_applied {
            return vec![];
        }

        let initial_delta = 10;
        let cmd = AdjustStock {
            scope,
            record_id: correlation.0,
            delta: initial_delta,
            reason: None,
            occurred_at: OffsetDateTime::now_utc(),
        };

        vec![
            SagaAction::Emit {
                event_type: "stock_init_requested".to_string(),
                payload: serde_json::to_value(ItemSagaEvent::StockInitRequested {
                    item_id: correlation.0,
                    delta: initial_delta,
                })
                .unwrap(),
            },
            SagaAction::Command {
                aggregate_type: "item".to_string(),
                command_type: "adjust".to_string(),
                payload: serde_json::to_value(&cmd).unwrap(),
            },
        ]
    }
}
