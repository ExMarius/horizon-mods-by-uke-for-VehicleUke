fn detach(game: &mut Game<'_>, id: i32) {
    if game.remote.is_none() {
        return;
    }
    let catalog = crate::game::general::general_type_catalog();
    let index = game
        .resident_entities
        .general
        .rows
        .iter()
        .position(|row| row.id == id as u32 && catalog.key(row.type_slot) == "vehicleuke:car");
    if let Some(index) = index {
        game.resident_entities.general.rows.remove(index);
    }
}
