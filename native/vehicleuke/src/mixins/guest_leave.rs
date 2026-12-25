fn car_guest_leave(game: &Game<'_>, vehicle: u32) -> std::ops::ControlFlow<()> {
    if crate::game::seats::vehicleuke_roles::car(game, vehicle).is_none() {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(host) = game.lan.as_ref() else {
        return std::ops::ControlFlow::Continue(());
    };
    let passengers = crate::game::seats::vehicleuke_roles::remaining(game, vehicle);
    if passengers.is_empty() {
        return std::ops::ControlFlow::Continue(());
    }
    // release_removed_vehicle runs after the departing guest's state has been committed.
    // Send the corrected list to the riders who remain, not to the guest who just left.
    for guest in host
        .hub
        .guests
        .iter()
        .filter(|guest| game.guest_current_vehicle(guest.conn) == Some(vehicle))
    {
        guest.send(
            &horizon_protocol::packets::play::Clientbound::SetPassengers(
                horizon_protocol::packets::play::SetPassengers {
                    vehicle: vehicle as i32,
                    passengers: passengers.clone(),
                },
            ),
        );
    }
    std::ops::ControlFlow::Continue(())
}
