use crate::utility::Identity;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Entity {
    pub org_id: Identity,
    pub site_id: Option<Identity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntityCtx {
    entity: Entity,
    principal_id: Identity,
}
