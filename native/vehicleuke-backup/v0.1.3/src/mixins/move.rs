fn move_car(
    game: &mut Game<'_>,
    entity: mod_api::EntityRef,
    x: f64,
    y: f64,
    z: f64,
) -> std::ops::ControlFlow<bool> {
    if !matches!(game.native_entity_target(entity), Some(Target::General(_))) {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(row) = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == entity.id())
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if super::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car" {
        return std::ops::ControlFlow::Continue(());
    }
    if row.mount.is_some() || ![x, y, z].iter().all(|value| value.is_finite()) {
        return std::ops::ControlFlow::Break(false);
    }
    let position = row.position;
    if !super::native_entity_moves::in_bounds([position.x + x, position.y + y, position.z + z]) {
        return std::ops::ControlFlow::Break(false);
    }
    let Some(handle) = game.native_walk_entity(entity.id()) else {
        return std::ops::ControlFlow::Break(false);
    };
    std::ops::ControlFlow::Break(
        game.displace_walk_entity(handle, Vec3::new(x, y, z), MoverType::SelfMovement)
            .is_some(),
    )
}
