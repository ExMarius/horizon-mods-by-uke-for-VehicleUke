fn car_dismount(game: &mut Game<'_>) -> std::ops::ControlFlow<()> {
    let Some(id) = game.riding else {
        return std::ops::ControlFlow::Continue(());
    };
    // Snapshot the row before the mount callback can mutate the game. The car's center remains
    // the safe dismount point; never clear another rider's link or the shared passenger list.
    let Some(row) = crate::game::seats::vehicleuke_roles::car(game, id) else {
        return std::ops::ControlFlow::Continue(());
    };
    let at = row.position;
    if !game.native_may_leave(id) || game.riding != Some(id) {
        return std::ops::ControlFlow::Break(());
    }
    game.riding = None;
    if let Some(player) = game.player.as_mut() {
        game.previous_position = player.position;
        player.position = Vec3::new(at.x, at.y + 1.65, at.z);
        player.velocity = Vec3::ZERO;
        player.fall_distance = 0.0;
    }
    std::ops::ControlFlow::Break(())
}
