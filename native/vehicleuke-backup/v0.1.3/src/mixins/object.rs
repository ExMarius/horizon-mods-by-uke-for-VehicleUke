fn object(
    game: &Game<'_>,
    id: i32,
) -> std::ops::ControlFlow<Option<([f64; 3], [f64; 3], [f64; 3])>> {
    let Some(row) = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == crate::game::wire_entity_id_to_u32(id))
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if super::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || game
            .persist
            .removals
            .contains(&super::commands::Target::General(row.id))
    {
        return std::ops::ControlFlow::Continue(());
    }
    let bounds = super::entity::Entity::bounds(row);
    let (min, max, at) = (bounds.min_position(), bounds.max_position(), row.position);
    std::ops::ControlFlow::Break(Some((
        [min.x, min.y, min.z],
        [max.x, max.y, max.z],
        [at.x, at.y, at.z],
    )))
}
