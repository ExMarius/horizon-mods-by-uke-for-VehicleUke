fn render_bounds(row: &GeneralRow, at: Vec3) -> std::ops::ControlFlow<Aabb> {
    if general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || row.render_bounds_override.is_some()
    {
        return std::ops::ControlFlow::Continue(());
    }
    std::ops::ControlFlow::Break(Aabb::new(
        Vec3::new(at.x - 1.65, at.y, at.z - 1.65),
        Vec3::new(at.x + 1.65, at.y + 1.40, at.z + 1.65),
    ))
}
