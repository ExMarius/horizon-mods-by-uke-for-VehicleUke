fn remote_rider(game: &mut Game<'_>, id: u32) {
    if !game
        .remote
        .as_ref()
        .is_some_and(|remote| remote.level_players.contains_key(&(id as i32)))
    {
        return;
    }
    let Some(index) = game.mobs.iter().position(|mob| mob.id == id) else {
        return;
    };
    let Some(vehicle) = game.mobs[index]
        .extra
        .mount
        .filter(|_| game.mobs[index].extra.passenger)
    else {
        return;
    };
    let Some(row) = game.resident_entities.general.rows.iter().find(|row| {
        row.id == vehicle
            && crate::game::general::general_type_catalog().key(row.type_slot) == "vehicleuke:car"
    }) else {
        return;
    };
    let yaw = row.rotation[0];
    if !yaw.is_finite() {
        return;
    }
    let previous = if row.previous_rotation[0].is_finite() {
        row.previous_rotation[0]
    } else {
        yaw
    };
    // General cars are not living mounts: keep the body on the car's yaw and let the head
    // turn independently, just as the local avatar does when boarding a general entity.
    let mob = &mut game.mobs[index];
    mob.previous_body_yaw = previous;
    mob.body_yaw = yaw;
    mob.extra.vehicle_body = None;
}
