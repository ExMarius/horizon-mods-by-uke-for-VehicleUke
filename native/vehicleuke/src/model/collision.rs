use super::*;

pub fn build() -> Vec<Part> {
    let mut parts = Vec::new();
    let mut p = Part::new("collision_chassis");
    bevel_box(
        &mut p,
        [-0.60, 0.29, -1.10],
        [0.60, 0.39, 1.10],
        0.08,
        Material::Collision,
    );
    for side in [-1.0_f32, 1.0] {
        let (x0, x1) = if side > 0.0 {
            (0.60, 0.74)
        } else {
            (-0.74, -0.60)
        };
        bevel_box(
            &mut p,
            [x0, 0.30, -0.395],
            [x1, 0.39, 0.395],
            0.025,
            Material::Collision,
        );
    }
    for z in [-1.18, 1.18] {
        bevel_box(
            &mut p,
            [-0.82, 0.32, z - 0.02],
            [0.82, 0.34, z + 0.02],
            0.008,
            Material::Collision,
        );
    }
    parts.push(p);
    let mut p = Part::new("collision_hood");
    bevel_box(
        &mut p,
        [-0.70, 0.66, 0.43],
        [0.70, 0.82, 1.18],
        0.04,
        Material::Collision,
    );
    parts.push(p);
    let mut p = Part::new("collision_rear_deck");
    bevel_box(
        &mut p,
        [-0.70, 0.66, -1.18],
        [0.70, 0.78, -0.48],
        0.04,
        Material::Collision,
    );
    parts.push(p);
    for (name, direction) in [
        ("collision_front_bumper", 1.0_f32),
        ("collision_rear_bumper", -1.0),
    ] {
        let mut p = Part::new(name);
        let zs: [f32; 4] = if direction > 0.0 {
            [1.18, 1.22, 1.26, 1.28]
        } else {
            [-1.28, -1.26, -1.22, -1.18]
        };
        let rings = zs.map(|z| {
            let t = ((z.abs() - 1.18) / 0.10).clamp(0.0, 1.0);
            let w = (0.84 * (1.0 - t * t).sqrt()).max(0.01);
            let top = exterior::top_y(w, z);
            let center = exterior::top_y(0.0, z);
            vec![
                [-w, 0.32, z],
                [w, 0.32, z],
                [w, top, z],
                [0.0, center, z],
                [-w, top, z],
            ]
        });
        surface::loft_rings(&mut p, &rings, Material::Collision, true);
        parts.push(p);
    }
    for (name, side) in [
        ("collision_left_door", 1.0_f32),
        ("collision_right_door", -1.0),
    ] {
        let mut p = Part::new(name);
        box_at(
            &mut p,
            [side.min(0.0) * 0.86 + side.max(0.0) * 0.70, 0.43, -0.38],
            [side.max(0.0) * 0.86 + side.min(0.0) * 0.70, 0.75, 0.38],
            Material::Collision,
        );
        parts.push(p);
    }
    for (name, side, z) in [
        ("collision_arch_front_left", 1.0, WHEEL_Z),
        ("collision_arch_front_right", -1.0, WHEEL_Z),
        ("collision_arch_rear_left", 1.0, -WHEEL_Z),
        ("collision_arch_rear_right", -1.0, -WHEEL_Z),
    ] {
        let mut p = Part::new(name);
        let half = exterior::arch_half(ARCH_OUTER);
        for i in 0..ARCH_SEGMENTS {
            let z0 = z - half + 2.0 * half * i as f32 / ARCH_SEGMENTS as f32;
            let z1 = z - half + 2.0 * half * (i + 1) as f32 / ARCH_SEGMENTS as f32;
            let a = exterior::side_point(side, z0, 1.0);
            let b = exterior::side_point(side, z1, 1.0);
            let c = [side * ARCH_X_IN, exterior::inner_arch_y(z1), z1];
            let d = [side * ARCH_X_IN, exterior::inner_arch_y(z0), z0];
            surface::quad(&mut p, [a, b, c, d], Material::Collision, [0.0, 1.0, 0.0]);
        }
        parts.push(p);
    }
    for (name, x, z) in [
        ("collision_wheel_front_left", WHEEL_CENTER_X, WHEEL_CENTER_Z),
        (
            "collision_wheel_front_right",
            -WHEEL_CENTER_X,
            WHEEL_CENTER_Z,
        ),
        ("collision_wheel_rear_left", WHEEL_CENTER_X, -WHEEL_CENTER_Z),
        (
            "collision_wheel_rear_right",
            -WHEEL_CENTER_X,
            -WHEEL_CENTER_Z,
        ),
    ] {
        let mut p = Part::new(name);
        cylinder(
            &mut p,
            [x - WHEEL_HALF_WIDTH, WHEEL_Y, z],
            [x + WHEEL_HALF_WIDTH, WHEEL_Y, z],
            WHEEL_RADIUS,
            24,
            Material::Collision,
        );
        parts.push(p);
    }
    let mut p = Part::new("collision_cabin_frame");
    for side in [-1.0, 1.0] {
        beam(
            &mut p,
            [side * 0.70, exterior::top_y(0.70, 0.48), 0.48],
            [side * 0.61, 1.18, 0.28],
            0.035,
            Material::Collision,
        );
        beam(
            &mut p,
            [side * 0.70, exterior::top_y(0.70, -0.48), -0.48],
            [side * 0.62, 1.08, -0.54],
            0.035,
            Material::Collision,
        );
    }
    beam(
        &mut p,
        [-0.61, 1.18, 0.28],
        [0.61, 1.18, 0.28],
        0.035,
        Material::Collision,
    );
    beam(
        &mut p,
        [-0.62, 1.08, -0.54],
        [0.62, 1.08, -0.54],
        0.035,
        Material::Collision,
    );
    parts.push(p);
    for (name, side) in [
        ("collision_mirror_left", 1.0_f32),
        ("collision_mirror_right", -1.0),
    ] {
        let mut p = Part::new(name);
        box_at(
            &mut p,
            [side.min(0.0) * 0.99 + side.max(0.0) * 0.88, 0.87, 0.27],
            [side.max(0.0) * 0.99 + side.min(0.0) * 0.88, 0.98, 0.44],
            Material::Collision,
        );
        parts.push(p);
    }
    for part in &mut parts {
        if !part.name.starts_with("collision_wheel_") {
            part.fit_body();
        }
    }
    parts
}
