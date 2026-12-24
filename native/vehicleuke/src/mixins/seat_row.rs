fn car_seat(game: &Game<'_>, id: u32) -> std::ops::ControlFlow<Option<Seat>> {
    let Some(row) = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == id)
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if super::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || game
            .persist
            .removals
            .contains(&super::commands::Target::General(id))
    {
        return std::ops::ControlFlow::Continue(());
    }
    let yaw = if row.rotation[0].is_finite() {
        f64::from(row.rotation[0]).to_radians()
    } else {
        0.0
    };
    let (sin, cos) = yaw.sin_cos();
    let (width, _) = row.effective_dimensions();
    let at = row.position;
    std::ops::ControlFlow::Break(Some(Seat {
        position: Vec3::new(
            at.x + 0.4012 * cos + 0.09075 * sin,
            at.y,
            at.z + 0.4012 * sin - 0.09075 * cos,
        ),
        height: 0.78,
        width: width as f32,
    }))
}
