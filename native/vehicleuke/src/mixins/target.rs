fn target(mut hits: Vec<(i32, f64, [f64; 3])>, game: &Game<'_>) -> Vec<(i32, f64, [f64; 3])> {
    let Some((eye, direction)) = game.aim() else {
        return hits;
    };
    let reach = game.entity_interaction_range();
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
        // The stock general-entity pick can also see this car. Prefer our yaw-aware
        // collision box; remove its stock square hit even if that box is not hit.
        hits.retain(|(id, _, _)| *id != row.id as i32);
        let bounds = super::entity::Entity::bounds(row);
        let Some(distance) = ray_box(eye, direction, reach, bounds) else {
            continue;
        };
        let position = row.position;
        hits.push((
            row.id as i32,
            distance,
            [position.x, position.y, position.z],
        ));
    }
    hits
}
