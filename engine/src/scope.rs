use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StreamScope {
    Entity { entity_id: Uuid },
    EntitySite { entity_id: Uuid, site_id: Uuid },
}

impl StreamScope {
    pub fn table_name(&self) -> &'static str {
        match self {
            StreamScope::Entity { .. } => "entity_events",
            StreamScope::EntitySite { .. } => "site_events",
        }
    }
}
