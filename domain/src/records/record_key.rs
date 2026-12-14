use super::RecordType;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OrgId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SiteId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    Org,
    Site(SiteId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RecordKey {
    org: OrgId,
    scope: Scope,
    record_type: RecordType,
    record_id: RecordId,
}

impl RecordKey {
    pub fn org_scope(org: OrgId, record_type: RecordType, record_id: RecordId) -> Self {
        Self {
            org,
            scope: Scope::Org,
            record_type,
            record_id,
        }
    }

    pub fn site_scope(
        org: OrgId,
        site: SiteId,
        record_type: RecordType,
        record_id: RecordId,
    ) -> Self {
        Self {
            org,
            scope: Scope::Site(site),
            record_type,
            record_id,
        }
    }

    pub fn org(&self) -> &OrgId {
        &self.org
    }

    pub fn scope(&self) -> Scope {
        self.scope
    }

    pub fn site_id(&self) -> Option<SiteId> {
        match self.scope {
            Scope::Org => None,
            Scope::Site(s) => Some(s),
        }
    }

    pub fn record_type(&self) -> &RecordType {
        &self.record_type
    }

    pub fn record_id(&self) -> &RecordId {
        &self.record_id
    }

    pub fn is_org_scope(&self) -> bool {
        matches!(self.scope, Scope::Org)
    }
}
