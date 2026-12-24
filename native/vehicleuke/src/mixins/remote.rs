fn remote(game: &mut Game<'_>, data: &[u8]) {
    let Ok(horizon_protocol::general_entity::Message::Spawn(spawn)) =
        horizon_protocol::general_entity::decode(data)
    else {
        return;
    };
    if spawn.kind != "vehicleuke:car"
        || game
            .remote
            .as_ref()
            .is_none_or(|remote| remote.entities.contains_key(&spawn.id))
    {
        return;
    }
    let catalog = crate::game::general::general_type_catalog();
    let Some(type_slot) = catalog.slot(&spawn.kind) else {
        return;
    };
    let id = spawn.id as u32;
    let at =
        horizon_core::geometry::Vec3::new(spawn.position[0], spawn.position[1], spawn.position[2]);
    let rows = &mut game.resident_entities.general.rows;
    if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
        row.uuid = horizon_client::lan::playerdata::uuid_ints(spawn.uuid);
        row.type_slot = type_slot;
        row.position = at;
        row.previous = at;
        row.rotation = [spawn.yaw, spawn.pitch];
        row.previous_rotation = row.rotation;
        row.velocity = horizon_core::geometry::Vec3::new(
            spawn.velocity[0],
            spawn.velocity[1],
            spawn.velocity[2],
        );
        row.age = 0;
        row.dimensions_override = None;
        row.render_bounds_override = Some([[-2.55, 0.0, -2.55], [2.55, 1.55, 2.55]]);
        row.pickable_override = None;
        row.fall_distance = 0.0;
        row.payload_version = catalog.payload_version(type_slot);
        row.payload_bytes.clear();
        row.custom_name = None;
        row.custom_name_visible = false;
        row.mount = None;
        row.vehicle_order = 0;
        row.boarding_cooldown = 0;
        return;
    }
    rows.push(crate::game::general::GeneralRow {
        id,
        uuid: horizon_client::lan::playerdata::uuid_ints(spawn.uuid),
        join: horizon_client::join_seq::JoinSeq::UNJOINED,
        type_slot,
        position: at,
        previous: at,
        velocity: horizon_core::geometry::Vec3::new(
            spawn.velocity[0],
            spawn.velocity[1],
            spawn.velocity[2],
        ),
        rotation: [spawn.yaw, spawn.pitch],
        previous_rotation: [spawn.yaw, spawn.pitch],
        age: 0,
        dimensions_override: None,
        render_bounds_override: Some([[-2.55, 0.0, -2.55], [2.55, 1.55, 2.55]]),
        pickable_override: None,
        fall_distance: 0.0,
        payload_version: catalog.payload_version(type_slot),
        payload_bytes: Vec::new(),
        custom_name: None,
        custom_name_visible: false,
        mount: None,
        vehicle_order: 0,
        boarding_cooldown: 0,
        attachment_lifetime: Default::default(),
        base: Default::default(),
    });
}
