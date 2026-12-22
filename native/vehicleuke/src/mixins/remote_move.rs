fn move_car_remote(
    game: &mut Game<'_>,
    id: i32,
    path: &Option<Path>,
    rotation: Option<(f32, f32)>,
    on_ground: bool,
    packet: MovePacket,
) -> std::ops::ControlFlow<()> {
    let Some(row) = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == id as u32)
    else {
        return std::ops::ControlFlow::Continue(());
    };
    if crate::game::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || game
            .persist
            .removals
            .contains(&crate::game::commands::Target::General(row.id))
    {
        return std::ops::ControlFlow::Continue(());
    }
    let Some(remote) = game.remote.as_mut() else {
        return std::ops::ControlFlow::Continue(());
    };
    if remote
        .entities
        .get(&id)
        .is_some_and(|tracked| tracked.kind != "vehicleuke:car")
    {
        return std::ops::ControlFlow::Continue(());
    }
    let current = [row.position.x, row.position.y, row.position.z];
    let target = path.as_ref().map(Path::end);
    if let Some(tracked) = remote.entities.get_mut(&id) {
        if let Some(target) = target {
            tracked.position = target;
        }
    }
    remote.general_entities.set_on_ground(id, on_ground);
    let target =
        target.unwrap_or_else(|| remote.lerps.get(&id).map_or(current, |lerp| lerp.target));
    let far = target
        .iter()
        .zip(current)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        > 4096.0;
    if packet == MovePacket::Teleport || far {
        remote.lerps.remove(&id);
        if let Some(row) = game
            .resident_entities
            .general
            .rows
            .iter_mut()
            .find(|row| row.id == id as u32)
        {
            if path.is_some() {
                row.position = Vec3::new(target[0], target[1], target[2]);
                row.previous = row.position;
            }
            if let Some((yaw, pitch)) = rotation {
                row.rotation = [yaw, pitch];
                row.previous_rotation = row.rotation;
            }
        }
        return std::ops::ControlFlow::Break(());
    }
    let rotation = rotation.or_else(|| remote.lerps.get(&id).and_then(|lerp| lerp.rotation));
    remote.lerps.insert(
        id,
        super::Lerp {
            target,
            rotation,
            steps: 3,
        },
    );
    std::ops::ControlFlow::Break(())
}
