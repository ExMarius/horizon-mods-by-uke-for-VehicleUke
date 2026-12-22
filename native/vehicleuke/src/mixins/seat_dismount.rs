fn car_dismount(game: &mut Game<'_>) -> std::ops::ControlFlow<()> {
    let Some(id) = game.riding else {
        return std::ops::ControlFlow::Continue(());
    };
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
    if !game.native_may_leave(id) {
        return std::ops::ControlFlow::Break(());
    }
    let at = row.position;
    game.riding = None;
    if let Some(player) = game.player.as_mut() {
        game.previous_position = player.position;
        player.position = Vec3::new(at.x, at.y + 1.25, at.z);
        player.velocity = Vec3::ZERO;
        player.fall_distance = 0.0;
    }
    std::ops::ControlFlow::Break(())
}
