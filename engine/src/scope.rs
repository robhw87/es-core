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

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn stream_scope_table_name() {
        let entity_id = Uuid::new_v4();
        let scope = StreamScope::Entity { entity_id };
        assert_eq!(scope.table_name(), "entity_events");
    }

    #[test]
    fn entity_site_scope_table_name() {
        let entity_id = Uuid::new_v4();
        let site_id = Uuid::new_v4();
        let scope = StreamScope::EntitySite { entity_id, site_id };
        assert_eq!(scope.table_name(), "site_events");
    }
}
