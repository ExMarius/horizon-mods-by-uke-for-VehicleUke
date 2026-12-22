fn tick(game: &mut Game<'_>, running: bool) {
    let Some(remote) = game.remote.as_ref() else {
        return;
    };
    let catalog = crate::game::general::general_type_catalog();
    if game.resident_entities.general.rows.iter().any(|row| {
        catalog.key(row.type_slot) == "vehicleuke:car"
            && !remote
                .entities
                .get(&(row.id as i32))
                .is_some_and(|tracked| tracked.kind == "vehicleuke:car")
    }) {
        game.resident_entities.general.rows.retain(|row| {
            catalog.key(row.type_slot) != "vehicleuke:car"
                || remote
                    .entities
                    .get(&(row.id as i32))
                    .is_some_and(|tracked| tracked.kind == "vehicleuke:car")
        });
    }
    if !running {
        return;
    }
    for row in game.resident_entities.general.rows.iter_mut() {
        if catalog.key(row.type_slot) != "vehicleuke:car"
            || game
                .persist
                .removals
                .contains(&crate::game::commands::Target::General(row.id))
            || !remote.entities.contains_key(&(row.id as i32))
        {
            continue;
        }
        row.age = row.age.wrapping_add(1);
        row.previous = row.position;
        row.previous_rotation = row.rotation;
        if let Some(lerp) = remote
            .lerps
            .get(&(row.id as i32))
            .filter(|lerp| lerp.steps > 0)
        {
            let n = f64::from(lerp.steps);
            row.position = Vec3::new(
                row.position.x + (lerp.target[0] - row.position.x) / n,
                row.position.y + (lerp.target[1] - row.position.y) / n,
                row.position.z + (lerp.target[2] - row.position.z) / n,
            );
            if let Some((yaw, pitch)) = lerp.rotation {
                let mut difference = (yaw - row.rotation[0]) % 360.0;
                if difference >= 180.0 {
                    difference -= 360.0;
                }
                if difference < -180.0 {
                    difference += 360.0;
                }
                row.rotation[0] += difference / lerp.steps as f32;
                row.rotation[1] += (pitch - row.rotation[1]) / lerp.steps as f32;
            }
        }
    }
}
