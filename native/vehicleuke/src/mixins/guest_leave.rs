fn car_guest_leave(game: &Game<'_>, entity: i32, released: Option<u32>) {
    let Some(vehicle) = released else {
        return;
    };
    if crate::game::seats::vehicleuke_roles::car(game, vehicle).is_none() {
        return;
    }
    let Some(host) = game.lan.as_ref() else {
        return;
    };
    let Some(guest) = host
        .hub
        .guests
        .iter()
        .find(|guest| guest.entity_id == entity)
    else {
        return;
    };
    if guest.vehicle.is_some() {
        return;
    }
    let passengers = crate::game::seats::vehicleuke_roles::remaining(game, vehicle);
    // Horizon's generic seat sends an empty list to the departing guest before this hook. The
    // other rider still belongs to the car; send the corrected list after the stock packet.
    if passengers.is_empty() {
        return;
    }
    let passengers: Vec<i32> = passengers.into_iter().filter(|&id| id != entity).collect();
    if passengers.is_empty() {
        return;
    }
    guest.send(
        &horizon_protocol::packets::play::Clientbound::SetPassengers(
            horizon_protocol::packets::play::SetPassengers {
                vehicle: vehicle as i32,
                passengers,
            },
        ),
    );
}
