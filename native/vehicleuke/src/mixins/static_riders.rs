fn car_static_riders(value: (), game: &mut Game<'_>, riding: &super::passengers::Riders) -> () {
    for (&vehicle, indices) in riding {
        let mut seats = Vec::new();
        for &index in indices {
            let Some(row) = crate::game::seats::vehicleuke_roles::car(game, vehicle) else {
                continue;
            };
            let Some(mob) = game.mobs.get(index) else {
                continue;
            };
            if !game
                .remote
                .as_ref()
                .is_some_and(|remote| remote.level_players.contains_key(&(mob.id as i32)))
            {
                continue;
            }
            let driver = crate::game::seats::vehicleuke_roles::driver(game, vehicle, Some(mob.id));
            seats.push((
                index,
                crate::game::seats::vehicleuke_roles::point(row, driver),
                crate::game::seats::vehicleuke_roles::previous_point(row, driver),
                row.rotation[0],
            ));
        }
        for (index, seat, previous, yaw) in seats {
            let mob = &mut game.mobs[index];
            mob.position = Vec3::new(seat.x, seat.y - 0.6, seat.z);
            mob.previous = Vec3::new(previous.x, previous.y - 0.6, previous.z);
            mob.velocity = Vec3::ZERO;
            mob.fall_distance = 0.0;
            mob.on_ground = false;
            if yaw.is_finite() {
                mob.body_yaw = yaw;
            }
        }
    }
    value
}
