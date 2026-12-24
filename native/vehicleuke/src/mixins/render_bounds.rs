fn render_bounds(row: &GeneralRow, at: Vec3) -> std::ops::ControlFlow<Aabb> {
    if general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || row.render_bounds_override.is_some()
    {
        return std::ops::ControlFlow::Continue(());
    }
    std::ops::ControlFlow::Break(Aabb::new(
        Vec3::new(at.x - 2.55, at.y, at.z - 2.55),
        Vec3::new(at.x + 2.55, at.y + 1.55, at.z + 2.55),
    ))
}
