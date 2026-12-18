use crate::{EngineError, StoredEvent};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusEnvelope(StoredEvent);

pub trait EventBus {
    fn publish(&self, envelope: BusEnvelope) -> Result<(), EngineError>;
    fn subscribe(&self) -> Subscription;
}

pub struct Subscription {
    rx: broadcast::Receiver<BusEnvelope>,
}

impl Subscription {
    pub async fn recv(&mut self) -> RecvOutcome {
        match self.rx.recv().await {
            Ok(envelope) => RecvOutcome::Envelope(envelope),
            Err(broadcast::error::RecvError::Lagged(n)) => RecvOutcome::Lagged(n),
            Err(broadcast::error::RecvError::Closed) => RecvOutcome::Closed,
        }
    }
}

pub enum RecvOutcome {
    Envelope(BusEnvelope),
    Lagged(u64), // missed n messages — log, optionally replay from store
    Closed,
}
pub struct InMemoryEventBus {
    tx: broadcast::Sender<BusEnvelope>,
}

impl InMemoryEventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _rx) = broadcast::channel(capacity);
        Self { tx }
    }
}

impl EventBus for InMemoryEventBus {
    fn publish(&self, envelope: BusEnvelope) -> Result<(), EngineError> {
        self.tx
            .send(envelope)
            .map(|_| ())
            .map_err(|e| EngineError::Publish(e.to_string()))
    }

    fn subscribe(&self) -> Subscription {
        Subscription {
            rx: self.tx.subscribe(),
        }
    }
}
