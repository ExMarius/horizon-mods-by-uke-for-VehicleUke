fn car_bounds(row: &GeneralRow) -> std::ops::ControlFlow<Aabb> {
    if general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || row.dimensions_override.is_some()
    {
        return std::ops::ControlFlow::Continue(());
    }
    let yaw = if row.rotation[0].is_finite() {
        f64::from(row.rotation[0]).to_radians()
    } else {
        0.0
    };
    let (sin, cos) = (yaw.sin().abs(), yaw.cos().abs());
    let x = 1.08 * cos + 1.80 * sin;
    let z = 1.08 * sin + 1.80 * cos;
    let at = row.position;
    std::ops::ControlFlow::Break(Aabb::new(
        Vec3::new(at.x - x, at.y, at.z - z),
        Vec3::new(at.x + x, at.y + 1.25, at.z + z),
    ))
}
