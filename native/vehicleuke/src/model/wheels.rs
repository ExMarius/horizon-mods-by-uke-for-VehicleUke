use super::*;

pub fn build(name: &'static str, positive: bool) -> Part {
    let mut p = Part::new(name);
    // The tire is profiled around its geometric centre: rounded sidewalls and a flat tread.
    let profile = [
        (-0.140, 0.245),
        (-0.132, 0.282),
        (-0.100, 0.300),
        (-0.055, 0.300),
        (-0.045, 0.294),
        (0.045, 0.294),
        (0.055, 0.300),
        (0.100, 0.300),
        (0.132, 0.282),
        (0.140, 0.245),
    ];
    for j in 0..profile.len() - 1 {
        for i in 0..WHEEL_SEGMENTS {
            let n = (i + 1) % WHEEL_SEGMENTS;
            let a = wheel_point(profile[j].0, profile[j].1, i);
            let b = wheel_point(profile[j].0, profile[j].1, n);
            let c = wheel_point(profile[j + 1].0, profile[j + 1].1, n);
            let d = wheel_point(profile[j + 1].0, profile[j + 1].1, i);
            let mat = if j == 3 || j == 4 || j == 5 {
                Material::Tread
            } else {
                Material::Tire
            };
            p.face([a, b, c, d], mat);
        }
    }
    for x in [-0.140, 0.140] {
        let outer = if x > 0.0 { 1.0 } else { -1.0 };
        band(
            &mut p,
            [x, 0.0, 0.0],
            [outer, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.170,
            0.245,
            WHEEL_SEGMENTS,
            Material::Tire,
        );
        band(
            &mut p,
            [x + outer * 0.007, 0.0, 0.0],
            [outer, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.205,
            0.218,
            WHEEL_SEGMENTS,
            Material::Tread,
        );
    }
    // The barrel is hollow, not a filled disc: the spokes and brake disc are visible through it.
    ring(
        &mut p,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        0.155,
        0.176,
        0.245,
        WHEEL_SEGMENTS,
        Material::RimDark,
    );
    for side in [-1.0, 1.0] {
        ring(
            &mut p,
            [side * 0.145, 0.0, 0.0],
            [side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.155,
            0.182,
            0.014,
            WHEEL_SEGMENTS,
            Material::Rim,
        );
        band(
            &mut p,
            [side * 0.155, 0.0, 0.0],
            [side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.176,
            WHEEL_RIM_OUTER,
            WHEEL_SEGMENTS,
            Material::Hub,
        );
        // The brake disc sits behind the spokes on each exposed side.
        cylinder(
            &mut p,
            [side * 0.100, 0.0, 0.0],
            [side * 0.112, 0.0, 0.0],
            0.132,
            24,
            Material::Brake,
        );
        for j in 0..8 {
            let a = TAU * j as f32 / 8.0;
            let y = 0.105 * a.cos();
            let z = 0.105 * a.sin();
            disk(
                &mut p,
                [side * 0.115, y, z],
                [side, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                0.008,
                6,
                Material::RimDark,
            );
        }
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.125 + side.max(0.0) * 0.108, 0.055, -0.095],
            [side.max(0.0) * 0.125 + side.min(0.0) * 0.108, 0.105, -0.045],
            0.008,
            Material::Caliper,
        );
        for j in 0..5 {
            let a = TAU * j as f32 / 5.0 + 0.18;
            spoke(&mut p, side, a);
        }
        cylinder(
            &mut p,
            [side * 0.145, 0.0, 0.0],
            [side * 0.170, 0.0, 0.0],
            0.052,
            12,
            Material::Hub,
        );
        cylinder(
            &mut p,
            [side * 0.170, 0.0, 0.0],
            [side * 0.176, 0.0, 0.0],
            0.025,
            10,
            Material::Paint,
        );
        for j in 0..5 {
            let a = TAU * j as f32 / 5.0 + 0.18;
            let y = 0.072 * a.cos();
            let z = 0.072 * a.sin();
            cylinder(
                &mut p,
                [side * 0.155, y, z],
                [side * 0.166, y, z],
                0.008,
                6,
                Material::MetalDark,
            );
        }
    }
    for face in &mut p.faces {
        for point in &mut face.points {
            *point = scale(*point, WHEEL_SCALE);
        }
    }
    if positive { p } else { p.mirrored(name) }
}

fn wheel_point(x: f32, r: f32, i: usize) -> V {
    let a = TAU * i as f32 / WHEEL_SEGMENTS as f32;
    [x, r * a.cos(), r * a.sin()]
}

fn spoke(p: &mut Part, side: f32, a: f32) {
    let inner = 0.040;
    let outer = 0.155;
    let (s, c) = a.sin_cos();
    let dir = [0.0, c, s];
    let tangent = [0.0, -s, c];
    let q = |r: f32, x: f32, w: f32| add([x, 0.0, 0.0], add(scale(dir, r), scale(tangent, w)));
    let x0 = side * 0.115;
    let x1 = side * 0.150;
    let a = q(inner, x0, -0.018);
    let b = q(inner, x0, 0.018);
    let c = q(outer, x0, 0.025);
    let d = q(outer, x0, -0.025);
    let e = q(inner, x1, -0.018);
    let f = q(inner, x1, 0.018);
    let g = q(outer, x1, 0.025);
    let h = q(outer, x1, -0.025);
    if side > 0.0 {
        p.face([a, b, c, d], Material::RimDark);
        p.face([e, h, g, f], Material::Rim);
        p.face([a, e, f, b], Material::Rim);
        p.face([b, f, g, c], Material::Rim);
        p.face([c, g, h, d], Material::Rim);
        p.face([d, h, e, a], Material::Rim);
    } else {
        p.face([d, c, b, a], Material::RimDark);
        p.face([f, g, h, e], Material::Rim);
        p.face([b, f, e, a], Material::Rim);
        p.face([c, g, f, b], Material::Rim);
        p.face([d, h, g, c], Material::Rim);
        p.face([a, e, h, d], Material::Rim);
    }
}
