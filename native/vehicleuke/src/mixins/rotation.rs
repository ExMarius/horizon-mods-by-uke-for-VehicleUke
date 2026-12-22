fn rotation(
    game: &mut Game<'_>,
    entity: mod_api::EntityRef,
    yaw: f32,
    pitch: f32,
) -> std::ops::ControlFlow<bool> {
    if !matches!(game.native_entity_target(entity), Some(Target::General(_))) {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(index) = game
        .resident_entities
        .general
        .rows
        .iter()
        .position(|row| row.id == entity.id())
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if super::general::general_type_catalog()
        .key(game.resident_entities.general.rows[index].type_slot)
        != "vehicleuke:car"
    {
        return std::ops::ControlFlow::Continue(());
    }
    if !yaw.is_finite() || !pitch.is_finite() {
        return std::ops::ControlFlow::Break(false);
    }
    let pitch = entity_pitch(pitch);
    game.resident_entities
        .general
        .rows
        .update(index, |row| row.rotation = [yaw, pitch]);
    std::ops::ControlFlow::Break(true)
}
