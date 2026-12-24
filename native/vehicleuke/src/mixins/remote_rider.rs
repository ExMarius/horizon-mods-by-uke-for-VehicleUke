fn remote_rider(game: &mut Game<'_>) {
    let Some(remote) = game.remote.as_ref() else {
        return;
    };
    let catalog = crate::game::general::general_type_catalog();
    for mob in &mut game.mobs {
        if !remote.level_players.contains_key(&(mob.id as i32)) || !mob.extra.passenger {
            continue;
        }
        let Some(vehicle) = mob.extra.mount else {
            continue;
        };
        let Some(row) = game
            .resident_entities
            .general
            .rows
            .iter()
            .find(|row| row.id == vehicle && catalog.key(row.type_slot) == "vehicleuke:car")
        else {
            continue;
        };
        let yaw = row.rotation[0];
        if !yaw.is_finite() {
            continue;
        }
        let previous = if row.previous_rotation[0].is_finite() {
            row.previous_rotation[0]
        } else {
            yaw
        };
        // General cars are not living mounts: keep the body on the car's yaw and let the head
        // turn independently, just as the local avatar does when boarding a general entity.
        let mut difference = (yaw - previous) % 360.0;
        if difference >= 180.0 {
            difference -= 360.0;
        } else if difference < -180.0 {
            difference += 360.0;
        }
        mob.previous_body_yaw = yaw - difference;
        mob.body_yaw = yaw;
        mob.extra.vehicle_body = None;
    }
}
