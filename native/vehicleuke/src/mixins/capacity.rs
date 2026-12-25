fn car_capacity(game: &Game<'_>, vehicle: u32) -> std::ops::ControlFlow<usize> {
    if crate::game::seats::vehicleuke_roles::car(game, vehicle).is_some() {
        std::ops::ControlFlow::Break(2)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
