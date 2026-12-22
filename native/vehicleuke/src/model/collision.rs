use super::*;

pub fn build() -> Vec<Part> {
    let mut parts = Vec::new();
    let mut p = Part::new("collision_chassis");
    bevel_box(
        &mut p,
        [-0.62, 0.29, -1.08],
        [0.62, 0.42, 1.08],
        0.08,
        Material::Collision,
    );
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
    for (name, z) in [
        ("collision_front_bumper", 1.18),
        ("collision_rear_bumper", -1.18),
    ] {
        let mut p = Part::new(name);
        bevel_box(
            &mut p,
            [-0.82, 0.34, z - 0.10],
            [0.82, 0.70, z + 0.10],
            0.06,
            Material::Collision,
        );
        parts.push(p);
    }
    for (name, side) in [
        ("collision_left_door", 1.0_f32),
        ("collision_right_door", -1.0),
    ] {
        let mut p = Part::new(name);
        box_at(
            &mut p,
            [side.min(0.0) * 0.88 + side.max(0.0) * 0.73, 0.43, -0.42],
            [side.max(0.0) * 0.88 + side.min(0.0) * 0.73, 0.75, 0.42],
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
        for i in 0..ARCH_SEGMENTS {
            let a = -0.16 + (PI + 0.32) * i as f32 / ARCH_SEGMENTS as f32;
            let b = -0.16 + (PI + 0.32) * (i + 1) as f32 / ARCH_SEGMENTS as f32;
            let aa = arch_point(side, z, a, ARCH_OUTER, ARCH_X_OUT);
            let bb = arch_point(side, z, b, ARCH_OUTER, ARCH_X_OUT);
            let cc = arch_point(side, z, b, ARCH_INNER, ARCH_X_IN);
            let dd = arch_point(side, z, a, ARCH_INNER, ARCH_X_IN);
            p.face([aa, bb, cc, dd], Material::Collision);
        }
        parts.push(p);
    }
    for (name, x, z) in [
        ("collision_wheel_front_left", WHEEL_X, WHEEL_Z),
        ("collision_wheel_front_right", -WHEEL_X, WHEEL_Z),
        ("collision_wheel_rear_left", WHEEL_X, -WHEEL_Z),
        ("collision_wheel_rear_right", -WHEEL_X, -WHEEL_Z),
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
            [side * 0.66, 0.76, 0.43],
            [side * 0.61, 1.19, 0.30],
            0.035,
            Material::Collision,
        );
        beam(
            &mut p,
            [side * 0.66, 0.76, -0.48],
            [side * 0.61, 1.17, -0.53],
            0.035,
            Material::Collision,
        );
        beam(
            &mut p,
            [side * 0.61, 1.19, 0.30],
            [side * 0.61, 1.17, -0.53],
            0.028,
            Material::Collision,
        );
    }
    beam(
        &mut p,
        [-0.61, 1.19, 0.30],
        [0.61, 1.19, 0.30],
        0.035,
        Material::Collision,
    );
    beam(
        &mut p,
        [-0.61, 1.17, -0.53],
        [0.61, 1.17, -0.53],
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
    parts
}
