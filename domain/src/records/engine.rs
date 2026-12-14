use super::{EventStore, Record, RecordCommand, RecordError, RecordKey};
use serde_json::from_value;

pub struct Engine<S: EventStore> {
    store: S,
}

impl<S: EventStore> Engine<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn execute<C>(&self, agg: &RecordKey, cmd: C) -> Result<Vec<C::Event>, RecordError>
    where
        C: RecordCommand,
        C::State: Record<Event = C::Event>,
    {
        let mut state = C::State::default();
        let existing = self.store.load(agg)?;
        for stored in &existing {
            let ev: C::Event = from_value(stored.payload.clone())?;
            state.apply(&ev);
        }

        let events = cmd
            .handle(&state)
            .map_err(|e| RecordError::Command(e.to_string()))?;

        let next_seq = existing.last().map(|e| e.sequence_number + 1).unwrap_or(1);

        self.store.append(agg, next_seq, &events)?;

        Ok(events)
    }
}
