use std::fmt;

use serde::{Serialize, de::DeserializeOwned};

pub trait Event:
    Serialize + DeserializeOwned + Clone + PartialEq + fmt::Debug + Sync + Send
{
    fn event_type(&self) -> &'static str;
    fn event_version(&self) -> u32;
}

pub trait PayloadContext:
    Serialize + DeserializeOwned + Clone + PartialEq + fmt::Debug + Sync + Send
{
    fn version(&self) -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    pub enum RecordEvent {
        Created(RecordCreate),
        AddedDetail(RecordDetail),
    }

    impl super::Event for RecordEvent {
        fn event_type(&self) -> &'static str {
            match self {
                Self::Created(_) => "record.create",
                Self::AddedDetail(_) => "record.add_detail",
            }
        }
        fn event_version(&self) -> u32 {
            match self {
                Self::Created(c) => c.version(),
                Self::AddedDetail(c) => c.version(),
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    pub enum RecordCreate {
        V1(RecordCreateV1),
    }

    impl PayloadContext for RecordCreate {
        fn version(&self) -> u32 {
            match self {
                Self::V1(_) => 1,
            }
        }
    }
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct RecordCreateV1 {
        pub record_code: String,
        // no created_at — the envelope's occurred_at owns the time
    }

    impl RecordCreateV1 {
        pub fn new(record_code: String) -> Self {
            Self { record_code }
        }
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    pub enum RecordDetail {
        V1(RecordDetailV1),
        V2(RecordDetailV2),
    }
    impl RecordDetail {
        fn version(&self) -> u32 {
            match self {
                Self::V1(_) => 1,
                Self::V2(_) => 2,
            }
        }
    }
    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    pub struct RecordDetailV1 {
        pub record_desc: String,
    }

    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    pub struct RecordDetailV2 {
        pub record_desc: String,
        pub record_status: String,
    }

    #[test]
    fn event_test() {
        let create_v1 = RecordCreateV1::new("rec-001".to_string());
        let rec_event = RecordEvent::Created(RecordCreate::V1(create_v1));
        println!("{:?}", rec_event);
        assert_eq!(rec_event.event_version(), 1);
        assert_eq!(rec_event.event_type(), "record.create");
    }
}
