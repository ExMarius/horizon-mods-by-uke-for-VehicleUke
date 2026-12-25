fn car_guest_boarded(
    game: &mut Game<'_>,
    conn: u32,
    before: Option<u32>,
) -> std::ops::ControlFlow<()> {
    let Some((gi, vehicle)) = game.lan.as_ref().and_then(|host| {
        let gi = host
            .hub
            .guests
            .iter()
            .position(|guest| guest.conn == conn)?;
        Some((gi, host.hub.guests[gi].vehicle?))
    }) else {
        return std::ops::ControlFlow::Continue(());
    };
    let Some(row) = crate::game::seats::vehicleuke_roles::car(game, vehicle) else {
        return std::ops::ControlFlow::Continue(());
    };
    let (at, guest_id) = (
        row.position,
        game.lan.as_ref().unwrap().hub.guests[gi].entity_id as u32,
    );
    if before == Some(vehicle) {
        return std::ops::ControlFlow::Break(());
    }
    let host_riders = usize::from(
        game.host_current_vehicle() == Some(vehicle)
            && crate::game::seats::vehicleuke_roles::host_id(game).is_none_or(|id| {
                game.lan.as_ref().is_none_or(|host| {
                    host.hub
                        .guests
                        .iter()
                        .all(|guest| guest.entity_id as u32 != id)
                })
            }),
    );
    let guest_riders = game.lan.as_ref().map_or(0, |host| {
        host.hub
            .guests
            .iter()
            .filter(|guest| game.guest_current_vehicle(guest.conn) == Some(vehicle))
            .count()
    });
    let mob_riders = game
        .mobs
        .iter()
        .filter(|mob| mob.extra.mount == Some(vehicle) && !mob.removed && mob.alive())
        .count();
    if host_riders + guest_riders + mob_riders > 2 {
        if let Some(host) = game.lan.as_mut() {
            host.hub.guests.update(gi, |guest| guest.vehicle = before);
        }
        return std::ops::ControlFlow::Break(());
    }
    let order = game.boarding_order(vehicle, guest_id, true);
    if let Some(host) = game.lan.as_mut() {
        host.hub
            .guests
            .update(gi, |guest| guest.vehicle_order = order);
    }
    let driver = crate::game::seats::vehicleuke_roles::driver(game, vehicle, Some(guest_id));
    let seat = crate::game::seats::vehicleuke_roles::point(
        crate::game::seats::vehicleuke_roles::car(game, vehicle).unwrap(),
        driver,
    );
    if let Some(host) = game.lan.as_mut() {
        host.hub.guests.update(gi, |guest| {
            guest.vehicle_good = Some([at.x, at.y, at.z]);
            guest.previous_position = guest.position;
            guest.position = [seat.x, seat.y - 0.6, seat.z];
            guest.on_ground = false;
        });
    }
    std::ops::ControlFlow::Break(())
}
