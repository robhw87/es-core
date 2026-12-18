use super::RecordError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RecordType(String);

impl RecordType {
    pub fn new(slug: &str) -> Result<Self, RecordError> {
        let t = slug.trim().to_ascii_lowercase();
        if t.is_empty() {
            return Err(RecordError::InvalidRecordType(slug.into()));
        }
        let valid = t
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !t.starts_with('-')
            && !t.ends_with('-')
            && !t.contains("--");
        if !valid {
            return Err(RecordError::InvalidRecordType(slug.into()));
        }
        Ok(Self(t))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RecordType {
    type Error = RecordError;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        RecordType::new(&s)
    }
}

impl From<RecordType> for String {
    fn from(rt: RecordType) -> String {
        rt.0
    }
}
