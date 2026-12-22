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
    let at = row.position;
    std::ops::ControlFlow::Break(Some(glam::DVec3::new(
        at.x,
        at.y + row.effective_dimensions().1,
        at.z,
    )))
}
