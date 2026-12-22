use super::*;

pub fn build(parts: &mut Vec<Part>) {
    chassis(parts);
    body(parts);
    hood(parts);
    rear_deck(parts);
    front(parts);
    rear(parts);
    doors(parts);
    arches(parts);
    frame(parts);
    mirrors(parts);
}

fn chassis(parts: &mut Vec<Part>) {
    let mut p = Part::new("chassis_undertray");
    bevel_box(
        &mut p,
        [-0.60, 0.29, -1.08],
        [0.60, 0.37, 1.08],
        0.10,
        Material::Underbody,
    );
    for x in [-0.52, 0.52] {
        box_at(
            &mut p,
            [x - 0.035, 0.29, -0.53],
            [x + 0.035, 0.35, 0.53],
            Material::Trim,
        );
    }
    parts.push(p);
}

fn body(parts: &mut Vec<Part>) {
    let mut p = Part::new("body_central_shell");
    // The central shell ends at x=.60: it never enters the tire's x=.64 inner edge.
    box_at(
        &mut p,
        [-0.60, 0.37, -0.43],
        [0.60, 0.38, 0.43],
        Material::PaintDark,
    );
    for side in [-1.0_f32, 1.0] {
        let zs = [-0.42, -0.25, 0.0, 0.25, 0.42];
        for j in 0..4 {
            let a = [side * 0.80, 0.75, zs[j]];
            let b = [side * 0.80, 0.75, zs[j + 1]];
            let c = [side * 0.69, 0.77, zs[j + 1]];
            let d = [side * 0.69, 0.77, zs[j]];
            if side > 0.0 {
                p.face([d, c, b, a], Material::PaintLight);
            } else {
                p.face([a, b, c, d], Material::PaintLight);
            }
        }
        box_at(
            &mut p,
            [side.min(0.0) * 0.72 + side.max(0.0) * 0.68, 0.43, -0.42],
            [side.max(0.0) * 0.72 + side.min(0.0) * 0.68, 0.72, 0.42],
            Material::PaintDark,
        );
    }
    parts.push(p);
}

fn hood(parts: &mut Vec<Part>) {
    let mut p = Part::new("hood");
    let zs = [0.43, 0.65, 0.90, 1.10, 1.18];
    let xs = [0.0, 0.34, 0.59, 0.69];
    let y = [
        [0.80, 0.80, 0.77, 0.75],
        [0.82, 0.815, 0.79, 0.77],
        [0.80, 0.795, 0.77, 0.75],
        [0.75, 0.745, 0.72, 0.70],
        [0.70, 0.695, 0.68, 0.66],
    ];
    for j in 0..4 {
        for k in 0..3 {
            for side in [-1.0, 1.0] {
                let a = [side * xs[k], y[j][k], zs[j]];
                let b = [side * xs[k + 1], y[j][k + 1], zs[j]];
                let c = [side * xs[k + 1], y[j + 1][k + 1], zs[j + 1]];
                let d = [side * xs[k], y[j + 1][k], zs[j + 1]];
                let m = if k == 0 {
                    Material::PaintLight
                } else {
                    Material::Paint
                };
                if side > 0.0 {
                    p.face([d, c, b, a], m);
                } else {
                    p.face([a, b, c, d], m);
                }
            }
        }
    }
    // The leading edge is a separate, thin, red panel, not a full box across the grille.
    box_at(
        &mut p,
        [-0.70, 0.66, 1.15],
        [0.70, 0.70, 1.21],
        Material::PaintDark,
    );
    for side in [-1.0, 1.0] {
        for (a, b) in [
            ([side * 0.43, 0.797, 0.55], [side * 0.43, 0.74, 1.08]),
            ([side * 0.58, 0.78, 0.60], [side * 0.58, 0.705, 1.08]),
        ] {
            beam(&mut p, a, b, 0.007, Material::PaintDark);
        }
    }
    parts.push(p);
    let mut vents = Part::new("hood_vents");
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.43;
        for j in 0..4 {
            let z = 0.78 + j as f32 * 0.028;
            let y = 0.807 - (z - 0.78) * 0.10;
            box_at(
                &mut vents,
                [x - 0.075, y, z - 0.006],
                [x + 0.075, y + 0.010, z + 0.006],
                Material::Trim,
            );
            box_at(
                &mut vents,
                [x - 0.065, y + 0.010, z - 0.003],
                [x + 0.065, y + 0.015, z + 0.003],
                Material::MetalDark,
            );
        }
    }
    parts.push(vents);
}

fn rear_deck(parts: &mut Vec<Part>) {
    let mut p = Part::new("rear_deck");
    let zs = [-1.17, -1.08, -0.80, -0.53];
    let xs = [0.0, 0.34, 0.59, 0.70];
    let y = [
        [0.70, 0.70, 0.68, 0.66],
        [0.74, 0.745, 0.72, 0.70],
        [0.77, 0.775, 0.75, 0.73],
        [0.76, 0.765, 0.75, 0.74],
    ];
    for j in 0..3 {
        for k in 0..3 {
            for side in [-1.0, 1.0] {
                let a = [side * xs[k], y[j][k], zs[j]];
                let b = [side * xs[k + 1], y[j][k + 1], zs[j]];
                let c = [side * xs[k + 1], y[j + 1][k + 1], zs[j + 1]];
                let d = [side * xs[k], y[j + 1][k], zs[j + 1]];
                if side > 0.0 {
                    p.face([d, c, b, a], Material::Paint);
                } else {
                    p.face([a, b, c, d], Material::Paint);
                }
            }
        }
    }
    box_at(
        &mut p,
        [-0.70, 0.66, -1.21],
        [0.70, 0.70, -1.15],
        Material::PaintDark,
    );
    for side in [-1.0, 1.0] {
        beam(
            &mut p,
            [side * 0.47, 0.735, -1.08],
            [side * 0.47, 0.765, -0.62],
            0.006,
            Material::PaintDark,
        );
    }
    parts.push(p);
}

fn front(parts: &mut Vec<Part>) {
    let mut p = Part::new("front_bumper");
    bevel_box(
        &mut p,
        [-0.80, 0.34, 1.10],
        [0.80, 0.43, 1.26],
        0.07,
        Material::Bumper,
    );
    for side in [-1.0_f32, 1.0] {
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.78 + side.max(0.0) * 0.29, 0.43, 1.13],
            [side.max(0.0) * 0.78 + side.min(0.0) * 0.29, 0.66, 1.23],
            0.045,
            Material::Paint,
        );
    }
    box_at(
        &mut p,
        [-0.76, 0.64, 1.15],
        [0.76, 0.70, 1.23],
        Material::PaintLight,
    );
    box_at(
        &mut p,
        [-0.29, 0.43, 1.235],
        [0.29, 0.465, 1.265],
        Material::Trim,
    );
    parts.push(p);
    let mut g = Part::new("front_grille");
    box_at(
        &mut g,
        [-0.29, 0.465, 1.205],
        [0.29, 0.62, 1.22],
        Material::Trim,
    );
    for x in [-0.285, 0.285] {
        box_at(
            &mut g,
            [x - 0.012, 0.46, 1.22],
            [x + 0.012, 0.63, 1.25],
            Material::MetalDark,
        );
    }
    for j in 0..7 {
        let x = -0.245 + j as f32 * 0.0815;
        box_at(
            &mut g,
            [x - 0.008, 0.47, 1.225],
            [x + 0.008, 0.61, 1.25],
            Material::MetalDark,
        );
    }
    for j in 0..3 {
        let y = 0.49 + j as f32 * 0.045;
        box_at(
            &mut g,
            [-0.27, y - 0.006, 1.25],
            [0.27, y + 0.006, 1.26],
            Material::Trim,
        );
    }
    parts.push(g);
    for (name, side) in [("front_light_left", 1.0), ("front_light_right", -1.0)] {
        let mut l = Part::new(name);
        let x = side * 0.55;
        bevel_box(
            &mut l,
            [x - 0.19, 0.53, 1.18],
            [x + 0.19, 0.68, 1.25],
            0.035,
            Material::LampHousing,
        );
        bevel_box(
            &mut l,
            [x - 0.15, 0.56, 1.245],
            [x + 0.15, 0.65, 1.265],
            0.025,
            Material::Headlight,
        );
        box_at(
            &mut l,
            [x - 0.13, 0.625, 1.266],
            [x + 0.13, 0.645, 1.275],
            Material::Drl,
        );
        box_at(
            &mut l,
            [x - 0.115, 0.565, 1.267],
            [x + 0.115, 0.585, 1.276],
            Material::Indicator,
        );
        for i in 0..3 {
            let lx = x - 0.10 + i as f32 * 0.10;
            box_at(
                &mut l,
                [lx - 0.006, 0.585, 1.278],
                [lx + 0.006, 0.62, 1.285],
                Material::MetalDark,
            );
        }
        parts.push(l);
    }
    plate(parts, "front_plate", 1.0, 1.270);
    let mut intake = Part::new("front_lower_intake");
    for side in [-1.0, 1.0] {
        let x = side * 0.55;
        box_at(
            &mut intake,
            [x - 0.14, 0.35, 1.263],
            [x + 0.14, 0.41, 1.275],
            Material::Trim,
        );
        for j in 0..4 {
            let xx = x - 0.10 + j as f32 * 0.065;
            box_at(
                &mut intake,
                [xx - 0.006, 0.355, 1.277],
                [xx + 0.006, 0.405, 1.285],
                Material::MetalDark,
            );
        }
    }
    parts.push(intake);
}

fn rear(parts: &mut Vec<Part>) {
    let mut p = Part::new("rear_bumper");
    bevel_box(
        &mut p,
        [-0.80, 0.34, -1.26],
        [0.80, 0.43, -1.10],
        0.07,
        Material::Bumper,
    );
    for side in [-1.0_f32, 1.0] {
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.78 + side.max(0.0) * 0.29, 0.43, -1.23],
            [side.max(0.0) * 0.78 + side.min(0.0) * 0.29, 0.66, -1.13],
            0.045,
            Material::Paint,
        );
    }
    box_at(
        &mut p,
        [-0.76, 0.64, -1.23],
        [0.76, 0.70, -1.15],
        Material::PaintLight,
    );
    for side in [-1.0, 1.0] {
        let x = side * 0.53;
        cylinder(
            &mut p,
            [x, 0.35, -1.20],
            [x, 0.35, -1.29],
            0.060,
            16,
            Material::MetalDark,
        );
        ring(
            &mut p,
            [x, 0.35, -1.285],
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            0.040,
            0.060,
            0.012,
            16,
            Material::Metal,
        );
    }
    parts.push(p);
    for (name, side) in [("rear_light_left", 1.0), ("rear_light_right", -1.0)] {
        let mut l = Part::new(name);
        let x = side * 0.55;
        bevel_box(
            &mut l,
            [x - 0.19, 0.53, -1.25],
            [x + 0.19, 0.68, -1.18],
            0.035,
            Material::LampHousing,
        );
        bevel_box(
            &mut l,
            [x - 0.15, 0.56, -1.265],
            [x + 0.15, 0.65, -1.245],
            0.025,
            Material::Tail,
        );
        box_at(
            &mut l,
            [x - 0.13, 0.625, -1.275],
            [x + 0.13, 0.645, -1.266],
            Material::Drl,
        );
        box_at(
            &mut l,
            [x - 0.115, 0.565, -1.276],
            [x + 0.115, 0.585, -1.267],
            Material::Indicator,
        );
        parts.push(l);
    }
    plate(parts, "rear_plate", -1.0, -1.270);
}

fn plate(parts: &mut Vec<Part>, name: &'static str, side: f32, z: f32) {
    let mut p = Part::new(name);
    box_at(
        &mut p,
        [-0.205, 0.40, z - side * 0.018],
        [0.205, 0.51, z + side * 0.018],
        Material::PlateBase,
    );
    // The image is only a plate label; the plate and its frame are actual 3D geometry.
    plane(
        &mut p,
        [0.0, 0.455, z + side * 0.019],
        [side, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        0.36,
        0.085,
        Material::Plate,
    );
    parts.push(p);
}

fn doors(parts: &mut Vec<Part>) {
    for (name, side) in [("door_left", 1.0), ("door_right", -1.0)] {
        let mut p = Part::new(name);
        let xs = [0.79, 0.86, 0.87, 0.80];
        let ys = [0.44, 0.58, 0.68, 0.75];
        let zs = [-0.39, 0.39];
        for k in 0..3 {
            let a = [side * xs[k], ys[k], zs[0]];
            let b = [side * xs[k], ys[k], zs[1]];
            let c = [side * xs[k + 1], ys[k + 1], zs[1]];
            let d = [side * xs[k + 1], ys[k + 1], zs[0]];
            if side > 0.0 {
                p.face([d, c, b, a], Material::Paint);
            } else {
                p.face([a, b, c, d], Material::Paint);
            }
        }
        for z in [-0.40, 0.40] {
            beam(
                &mut p,
                [side * 0.805, 0.46, z],
                [side * 0.855, 0.68, z],
                0.007,
                Material::PaintDark,
            );
        }
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.90 + side.max(0.0) * 0.82, 0.68, -0.23],
            [side.max(0.0) * 0.90 + side.min(0.0) * 0.82, 0.72, -0.08],
            0.012,
            Material::Trim,
        );
        box_at(
            &mut p,
            [side.min(0.0) * 0.915 + side.max(0.0) * 0.84, 0.69, -0.21],
            [side.max(0.0) * 0.915 + side.min(0.0) * 0.84, 0.705, -0.10],
            Material::Metal,
        );
        parts.push(p);
    }
    for (name, side) in [("sill_left", 1.0_f32), ("sill_right", -1.0)] {
        let mut p = Part::new(name);
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.86 + side.max(0.0) * 0.72, 0.34, -0.42],
            [side.max(0.0) * 0.86 + side.min(0.0) * 0.72, 0.43, 0.42],
            0.035,
            Material::PaintDark,
        );
        box_at(
            &mut p,
            [side.min(0.0) * 0.865 + side.max(0.0) * 0.74, 0.405, -0.34],
            [side.max(0.0) * 0.865 + side.min(0.0) * 0.74, 0.435, 0.34],
            Material::MetalDark,
        );
        parts.push(p);
    }
}

fn arches(parts: &mut Vec<Part>) {
    for (name, side, z) in [
        ("arch_front_left", 1.0, WHEEL_Z),
        ("arch_front_right", -1.0, WHEEL_Z),
        ("arch_rear_left", 1.0, -WHEEL_Z),
        ("arch_rear_right", -1.0, -WHEEL_Z),
    ] {
        let mut p = Part::new(name);
        let start = -0.16;
        let end = PI + 0.16;
        for i in 0..ARCH_SEGMENTS {
            let a = start + (end - start) * i as f32 / ARCH_SEGMENTS as f32;
            let b = start + (end - start) * (i + 1) as f32 / ARCH_SEGMENTS as f32;
            let outer_a = arch_point(side, z, a, ARCH_OUTER, ARCH_X_OUT);
            let outer_b = arch_point(side, z, b, ARCH_OUTER, ARCH_X_OUT);
            let inner_a = arch_point(side, z, a, ARCH_INNER, ARCH_X_OUT);
            let inner_b = arch_point(side, z, b, ARCH_INNER, ARCH_X_OUT);
            let wall_a = arch_point(side, z, a, ARCH_INNER, ARCH_X_IN);
            let wall_b = arch_point(side, z, b, ARCH_INNER, ARCH_X_IN);
            if side > 0.0 {
                p.face([inner_a, inner_b, outer_b, outer_a], Material::PaintDark);
                p.face([wall_a, wall_b, inner_b, inner_a], Material::Arch);
            } else {
                p.face([outer_a, outer_b, inner_b, inner_a], Material::PaintDark);
                p.face([inner_a, inner_b, wall_b, wall_a], Material::Arch);
            }
            // The fender is a sloped, curved skin above the arc, never a box above a tire.
            let top_a = [side * 0.68, 0.77, outer_a[2]];
            let top_b = [side * 0.68, 0.77, outer_b[2]];
            if side > 0.0 {
                p.face([outer_a, outer_b, top_b, top_a], Material::Paint);
            } else {
                p.face([top_a, top_b, outer_b, outer_a], Material::Paint);
            }
        }
        // Small end caps join the arch to the bumper/door without closing the wheel opening.
        for a in [start, end] {
            let o = arch_point(side, z, a, ARCH_OUTER, ARCH_X_OUT);
            let i = arch_point(side, z, a, ARCH_INNER, ARCH_X_IN);
            let q = [side * 0.68, 0.77, o[2]];
            let r = [side * 0.89, 0.34, o[2]];
            if side > 0.0 {
                p.face([o, i, r, q], Material::PaintDark);
            } else {
                p.face([q, r, i, o], Material::PaintDark);
            }
        }
        parts.push(p);
    }
    for (name, side, z) in [
        ("fender_front_left", 1.0, WHEEL_Z),
        ("fender_front_right", -1.0, WHEEL_Z),
        ("fender_rear_left", 1.0, -WHEEL_Z),
        ("fender_rear_right", -1.0, -WHEEL_Z),
    ] {
        let mut p = Part::new(name);
        let edge = if z > 0.0 { 1.23 } else { -1.23 };
        let near = if z > 0.0 { z + 0.39 } else { z - 0.39 };
        let a = [side * 0.88, 0.34, near];
        let b = [side * 0.82, 0.34, edge];
        let c = [side * 0.82, 0.65, edge];
        let d = [side * 0.88, 0.70, near];
        if side * edge > 0.0 {
            p.face([a, b, c, d], Material::Paint);
        } else {
            p.face([d, c, b, a], Material::Paint);
        }
        let e = [side * 0.70, 0.70, near];
        let f = [side * 0.70, 0.67, edge];
        if side * edge > 0.0 {
            p.face([e, f, c, d], Material::PaintLight);
        } else {
            p.face([d, c, f, e], Material::PaintLight);
        }
        parts.push(p);
    }
}

fn frame(parts: &mut Vec<Part>) {
    let mut p = Part::new("cabin_open_frame");
    for side in [-1.0, 1.0] {
        beam(
            &mut p,
            [side * 0.66, 0.76, 0.43],
            [side * 0.61, 1.19, 0.30],
            0.035,
            Material::Paint,
        );
        beam(
            &mut p,
            [side * 0.66, 0.76, -0.48],
            [side * 0.61, 1.17, -0.53],
            0.035,
            Material::Paint,
        );
        beam(
            &mut p,
            [side * 0.61, 1.19, 0.30],
            [side * 0.61, 1.17, -0.53],
            0.028,
            Material::PaintDark,
        );
        beam(
            &mut p,
            [side * 0.66, 0.76, 0.43],
            [side * 0.66, 0.76, -0.48],
            0.022,
            Material::PaintDark,
        );
        // Small inner trim follows the supports; it never fills a window opening.
        beam(
            &mut p,
            [side * 0.625, 0.78, 0.41],
            [side * 0.585, 1.17, 0.29],
            0.010,
            Material::Trim,
        );
    }
    beam(
        &mut p,
        [-0.61, 1.19, 0.30],
        [0.61, 1.19, 0.30],
        0.035,
        Material::Paint,
    );
    beam(
        &mut p,
        [-0.61, 1.17, -0.53],
        [0.61, 1.17, -0.53],
        0.035,
        Material::PaintDark,
    );
    parts.push(p);
}

fn mirrors(parts: &mut Vec<Part>) {
    for (name, side) in [("mirror_left", 1.0), ("mirror_right", -1.0)] {
        let mut p = Part::new(name);
        beam(
            &mut p,
            [side * 0.70, 0.86, 0.34],
            [side * 0.91, 0.91, 0.35],
            0.022,
            Material::Trim,
        );
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.99 + side.max(0.0) * 0.88, 0.87, 0.27],
            [side.max(0.0) * 0.99 + side.min(0.0) * 0.88, 0.98, 0.44],
            0.025,
            Material::Paint,
        );
        plane(
            &mut p,
            [side * 0.935, 0.925, 0.268],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.085,
            0.060,
            Material::Metal,
        );
        parts.push(p);
    }
}
