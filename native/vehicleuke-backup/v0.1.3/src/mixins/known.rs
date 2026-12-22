fn known(id: &str) -> std::ops::ControlFlow<bool> {
    if id == "vehicleuke:car" && super::general::general_type_catalog().slot(id).is_some() {
        std::ops::ControlFlow::Break(true)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
