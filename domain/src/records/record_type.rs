use super::RecordError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordType(String);

impl RecordType {
    pub fn new(domain: &str, subdomain: &str) -> Result<Self, RecordError> {
        let d = normalize_segment(domain)?;
        let s = normalize_segment(subdomain)?;
        Ok(Self(format!("{d}|{s}")))
    }

    pub fn parse(raw: &str) -> Result<Self, RecordError> {
        let mut parts = raw.split('|');
        let domain = parts
            .next()
            .ok_or_else(|| RecordError::InvalidRecordType(raw.into()))?;
        let subdomain = parts
            .next()
            .ok_or_else(|| RecordError::InvalidRecordType(raw.into()))?;
        if parts.next().is_some() {
            return Err(RecordError::InvalidRecordType(raw.into()));
        }
        Self::new(domain, subdomain)
    }

    pub fn domain(&self) -> &str {
        self.0.split('|').next().unwrap_or("")
    }

    pub fn subdomain(&self) -> &str {
        self.0.split('|').nth(1).unwrap_or("")
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn normalize_segment(s: &str) -> Result<String, RecordError> {
    let t = s.trim().to_ascii_lowercase();
    if t.is_empty() || t.contains('|') {
        return Err(RecordError::InvalidRecordType(s.into()));
    }
    Ok(t)
}
