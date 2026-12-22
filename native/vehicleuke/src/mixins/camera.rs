fn camera(game: &Game<'_>, boxes: &mut Vec<(usize, Aabb)>) {
    let catalog = super::general::general_type_catalog();
    for row in &game.resident_entities.general.rows {
        if catalog.key(row.type_slot) != "vehicleuke:car"
            || game
                .persist
                .removals
                .contains(&super::commands::Target::General(row.id))
            || game.same_camera_vehicle_chain(row.id)
        {
            continue;
        }
        if game.remote.as_ref().is_some_and(|remote| {
            !remote
                .entities
                .get(&(row.id as i32))
                .is_some_and(|tracked| tracked.kind == "vehicleuke:car")
        }) {
            continue;
        }
        boxes.push((row.id as usize, super::entity::Entity::bounds(row)));
    }
}
