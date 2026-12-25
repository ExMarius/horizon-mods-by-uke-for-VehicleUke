fn car_lan_riding(
    value: (),
    game: &Game<'_>,
    riding: &mut horizon_client::lan::entity::Riding,
) -> () {
    for (&vehicle, passengers) in &mut riding.passengers {
        if crate::game::seats::vehicleuke_roles::car(game, vehicle as u32).is_none() {
            continue;
        }
        crate::game::seats::vehicleuke_roles::order(game, vehicle as u32, passengers);
        for &extra in passengers.iter().skip(2) {
            if riding.vehicle.get(&extra) == Some(&vehicle) {
                riding.vehicle.remove(&extra);
            }
        }
        passengers.truncate(2);
    }
    value
}
