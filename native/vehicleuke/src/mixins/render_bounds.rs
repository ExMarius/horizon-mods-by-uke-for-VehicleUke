// The same conservative envelope is used for every catalog model; see the
// catalog bounds regression test in model/tests.rs.
fn render_bounds(row: &GeneralRow, at: Vec3) -> std::ops::ControlFlow<Aabb> {
    if general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || row.render_bounds_override.is_some()
    {
        return std::ops::ControlFlow::Continue(());
    }
    std::ops::ControlFlow::Break(Aabb::new(
        Vec3::new(at.x - 2.95, at.y, at.z - 2.95),
        Vec3::new(at.x + 2.95, at.y + 1.80, at.z + 2.95),
    ))
}
