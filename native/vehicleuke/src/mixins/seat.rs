fn seat(
    game: &Game<'_>,
    vehicle: u32,
    me: Option<u32>,
) -> std::ops::ControlFlow<Option<glam::DVec3>> {
    let Some(row) = crate::game::seats::vehicleuke_roles::car(game, vehicle) else {
        return std::ops::ControlFlow::Continue(());
    };
    let rider = me.or_else(|| {
        (game.riding == Some(vehicle))
            .then(|| crate::game::seats::vehicleuke_roles::local(game))
            .flatten()
    });
    let driver = crate::game::seats::vehicleuke_roles::driver(game, vehicle, rider);
    let at = crate::game::seats::vehicleuke_roles::point(row, driver);
    std::ops::ControlFlow::Break(Some(glam::DVec3::new(at.x, at.y, at.z)))
}
