fn seat(game: &Game<'_>, vehicle: u32) -> std::ops::ControlFlow<Option<glam::DVec3>> {
    let Some(row) = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == vehicle)
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if super::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || game
            .persist
            .removals
            .contains(&super::commands::Target::General(vehicle))
        || game.remote.as_ref().is_some_and(|remote| {
            !remote
                .entities
                .get(&(vehicle as i32))
                .is_some_and(|tracked| tracked.kind == "vehicleuke:car")
        })
    {
        return std::ops::ControlFlow::Continue(());
    }
    let yaw = if row.rotation[0].is_finite() {
        f64::from(row.rotation[0]).to_radians()
    } else {
        0.0
    };
    let (sin, cos) = yaw.sin_cos();
    let at = row.position;
    // The passenger point is separate from the physical height and cushion top.
    // Horizon subtracts 0.6 for the feet; the scaled avatar's hip meets the cushion.
    std::ops::ControlFlow::Break(Some(glam::DVec3::new(
        at.x + 0.4692 * cos + 0.0864 * sin,
        at.y + 0.75,
        at.z + 0.4692 * sin - 0.0864 * cos,
    )))
}
