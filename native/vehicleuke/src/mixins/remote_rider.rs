fn remote_rider(value: (), game: &mut Game<'_>) -> () {
    // `position_riders` seats every mob after the specialized static-seat pass. Keep this
    // correction at its return so the generic passenger pass cannot put two riders on one seat.
    if game.remote.is_some() {
        for index in 0..game.mobs.len() {
            let mob = &game.mobs[index];
            if !game
                .remote
                .as_ref()
                .is_some_and(|remote| remote.level_players.contains_key(&(mob.id as i32)))
                || !mob.extra.passenger
            {
                continue;
            }
            let Some(vehicle) = mob.extra.mount else {
                continue;
            };
            let Some(row) = crate::game::seats::vehicleuke_roles::car(game, vehicle) else {
                continue;
            };
            let yaw = row.rotation[0];
            let previous = if row.previous_rotation[0].is_finite() {
                row.previous_rotation[0]
            } else {
                yaw
            };
            let driver = crate::game::seats::vehicleuke_roles::driver(game, vehicle, Some(mob.id));
            let seat = crate::game::seats::vehicleuke_roles::point(row, driver);
            let previous_seat = crate::game::seats::vehicleuke_roles::previous_point(row, driver);
            let mob = &mut game.mobs[index];
            mob.position = Vec3::new(seat.x, seat.y - 0.6, seat.z);
            mob.previous = Vec3::new(previous_seat.x, previous_seat.y - 0.6, previous_seat.z);
            mob.velocity = Vec3::ZERO;
            mob.fall_distance = 0.0;
            mob.on_ground = false;
            if !yaw.is_finite() {
                continue;
            }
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
    value
}
