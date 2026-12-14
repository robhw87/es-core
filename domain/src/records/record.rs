use super::{RecordEvent, RecordKey, RecordType};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Records<E>
where
    E: RecordEvent,
{
    pub event_id: Uuid,
    pub record_key: RecordKey,
    pub sequence_number: u64,
    pub event_type: E,
}

pub trait Record: Default + Clone + Send + Sync {
    type Event: RecordEvent;
    fn record_type(&self) -> RecordType;
    fn apply(&mut self, event: &Self::Event);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    // pub fn new(first: T) -> Self {
    //     todo!(format!("{:?}", first))
    // }
    // pub fn from_vec(items: Vec<T>) -> Option<Self> {
    //     todo!()
    // }
    // pub fn push(mut self, item: T) -> Self {
    //     todo!()
    // }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn as_slice(&self) -> &[T] {
        todo!()
    }
    pub fn into_vec(self) -> Vec<T> {
        todo!()
    }
    pub fn first(&self) -> &T {
        todo!()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        todo!()
    }
}
