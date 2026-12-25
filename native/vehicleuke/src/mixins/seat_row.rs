fn car_seat(game: &Game<'_>, id: u32) -> std::ops::ControlFlow<Option<Seat>> {
    let Some(row) = crate::game::seats::vehicleuke_roles::car(game, id) else {
        return std::ops::ControlFlow::Continue(());
    };
    let rider = crate::game::seats::vehicleuke_roles::local(game);
    let driver = crate::game::seats::vehicleuke_roles::driver(game, id, rider);
    let at = crate::game::seats::vehicleuke_roles::point(row, driver);
    let (width, _) = row.effective_dimensions();
    std::ops::ControlFlow::Break(Some(Seat {
        position: Vec3::new(at.x, row.position.y, at.z),
        height: 0.75,
        width: width as f32,
    }))
}
