use domain::{entity::EntityError, records::RecordType};

pub fn entity_orchestrator() -> Result<(), EntityError> {
    let new_entity: RecordType =
        RecordType::parse("entity|main").map_err(EntityError::RecordError)?;
    Ok(())
}
