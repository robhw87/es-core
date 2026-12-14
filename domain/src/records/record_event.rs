use super::RecordKey;
use time::OffsetDateTime;
use uuid::Uuid;

pub trait RecordEvent:
    Clone + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + std::fmt::Debug
{
    type Ctx: Clone + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + std::fmt::Debug;
    type Error: std::error::Error + Send + Sync + 'static;
    fn event_type(&self) -> &'static str;
    fn occurred_at(&self) -> OffsetDateTime;
}

pub trait RecordCommand: Clone + Send + Sync + std::fmt::Debug {
    type Event: RecordEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    fn handle(&self) -> Result<Vec<Self::Event>, Self::Error>;
}

#[derive(Debug, Clone)]
pub struct Envelope {
    pub event_id: Uuid,
    pub record_key: RecordKey,
    pub sequence_number: u64,
    pub event_type: String,
    pub event_version: u32,
    pub occurred_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
    pub payload: serde_json::Value,
    pub metadata: serde_json::Value,
}

// #[derive(Debug, Clone)]
// pub struct StoredEvent<E> {
//     pub event_id: Uuid,
//     pub record_key: RecordKey,
//     pub sequence_number: u64,
//     pub event_type: String,
//     pub event_version: u32,
//     pub occurred_at: OffsetDateTime,
//     pub created_at: OffsetDateTime,
//     pub event: E,
// }
//
// impl<E: RecordEvent> StoredEvent<E> {
//     pub fn record_type(&self) -> &RecordType {
//         todo!()
//     }
//     pub fn event_type_str(&self) -> &str {
//         todo!()
//     }
// }

//
// pub trait RecordEvent:
//     Clone + Send + Sync + serde::Serialize + serde::de::DeserializeOwned + std::fmt::Debug
// {
//     type Ctx;
//     fn event_type(&self) -> &'static str;
//     fn event_version(&self) -> Self::Ctx;
//     fn occurred_at(&self) -> OffsetDateTime;
// }

//fn process<E: RecordEvent>(event: E) -> Result<(), EngineError>
//where
//    EngineError: From<E::Error>,     // or map_err with Box<dyn Error>
//{
//    let ctx = event.event_version()?;   // ? works via From<E::Error> for EngineError
//    // persist, route...
//    Ok(())
//}
//pub struct Engine<S: EventStore> {
//    store: S,
//}
//
//impl<S: EventStore> Engine<S> {
//    pub fn process<E: RecordEvent>(&self, event: E) -> Result<(), EngineError>
//    where
//        EngineError: From<E::Error>,
//        E::Ctx: Into<StoredRecord>, // engine's storage shape
//    {
//        // 1. Resolve version → domain-specific Ctx
//        let ctx = event.event_version()?;
//
//        // 2. Persist (engine's concern, domain-agnostic)
//        self.store.append(
//            event.event_type(),
//            event.occurred_at(),
//            ctx.into(), // Ctx → engine's StoredRecord
//        )?;
//
//        // 3. Route to subscribers (engine's concern)
//        self.publish(event.event_type(), event.occurred_at())?;
//
//        Ok(())
//    }
//}
