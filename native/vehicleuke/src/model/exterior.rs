use super::*;

const NAMES: [&str; 32] = [
    "chassis_undertray",
    "axle_front",
    "axle_rear",
    "body_central_shell",
    "hood",
    "hood_vents",
    "rear_deck",
    "front_bumper",
    "front_grille",
    "front_light_left",
    "front_light_right",
    "front_plate",
    "front_lower_intake",
    "rear_bumper",
    "rear_light_left",
    "rear_light_right",
    "rear_plate",
    "door_left",
    "door_right",
    "sill_left",
    "sill_right",
    "arch_front_left",
    "arch_front_right",
    "arch_rear_left",
    "arch_rear_right",
    "fender_front_left",
    "fender_front_right",
    "fender_rear_left",
    "fender_rear_right",
    "cabin_open_frame",
    "mirror_left",
    "mirror_right",
];

pub fn build(parts: &mut Vec<Part>) {
    let mut exterior = NAMES
        .iter()
        .map(|&name| Part::new(name))
        .collect::<Vec<_>>();
    chassis(&mut exterior);
    axles(&mut exterior);
    shell(&mut exterior);
    nose_top(&mut exterior, 1.0);
    nose_top(&mut exterior, -1.0);
    nose_lip(&mut exterior, 1.0);
    nose_lip(&mut exterior, -1.0);
    fascia(&mut exterior, 1.0);
    fascia(&mut exterior, -1.0);
    grille(&mut exterior);
    intakes(&mut exterior);
    lights(&mut exterior, 1.0);
    lights(&mut exterior, -1.0);
    plates(&mut exterior);
    arches(&mut exterior);
    sills(&mut exterior);
    doors(&mut exterior);
    hood_details(&mut exterior);
    frame(&mut exterior);
    mirrors(&mut exterior);
    parts.append(&mut exterior);
}

fn part<'a>(parts: &'a mut [Part], name: &str) -> &'a mut Part {
    parts
        .iter_mut()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("missing exterior part {name}"))
}

fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}

fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[points.len() - 1].0 {
        return points[points.len() - 1].1;
    }
    let slope = |i: usize| {
        if i == 0 {
            return (points[1].1 - points[0].1) / (points[1].0 - points[0].0);
        }
        if i + 1 == points.len() {
            return (points[i].1 - points[i - 1].1) / (points[i].0 - points[i - 1].0);
        }
        let a = (points[i].1 - points[i - 1].1) / (points[i].0 - points[i - 1].0);
        let b = (points[i + 1].1 - points[i].1) / (points[i + 1].0 - points[i].0);
        if a * b <= 0.0 {
            0.0
        } else {
            (points[i + 1].1 - points[i - 1].1) / (points[i + 1].0 - points[i - 1].0)
        }
    };
    for i in 0..points.len() - 1 {
        let (x0, y0) = points[i];
        let (x1, y1) = points[i + 1];
        if x <= x1 {
            let h = x1 - x0;
            let t = (x - x0) / h;
            let t2 = t * t;
            let t3 = t2 * t;
            return (2.0 * t3 - 3.0 * t2 + 1.0) * y0
                + (t3 - 2.0 * t2 + t) * h * slope(i)
                + (-2.0 * t3 + 3.0 * t2) * y1
                + (t3 - t2) * h * slope(i + 1);
        }
    }
    points[points.len() - 1].1
}

pub(super) fn width(z: f32) -> f32 {
    // The nose is a curved cap, not a second side wall. Keep its cross-section at the
    // shoulder width and let the side approach that width with a tangent, not a corner.
    curve(
        &[
            (-1.18, 0.84),
            (-1.17, 0.84),
            (-1.10, 0.88),
            (-0.78, 0.91),
            (-0.48, 0.86),
            (-0.38, 0.86),
            (0.0, 0.84),
            (0.38, 0.86),
            (0.48, 0.86),
            (0.78, 0.91),
            (1.10, 0.88),
            (1.17, 0.84),
            (1.18, 0.84),
        ],
        z.clamp(-1.18, 1.18),
    )
}

fn center_y(z: f32) -> f32 {
    curve(
        &[
            (-1.28, 0.66),
            (-1.18, 0.70),
            (-0.78, 0.78),
            (-0.48, 0.77),
            (-0.38, 0.78),
            (0.0, 0.78),
            (0.38, 0.78),
            (0.48, 0.80),
            (0.78, 0.80),
            (1.10, 0.75),
            (1.18, 0.70),
            (1.28, 0.66),
        ],
        z,
    )
}

fn shoulder_y(z: f32) -> f32 {
    curve(
        &[
            (-1.28, 0.68),
            (-1.18, 0.71),
            (-0.78, 0.82),
            (-0.48, 0.77),
            (-0.38, 0.77),
            (0.0, 0.76),
            (0.38, 0.77),
            (0.48, 0.80),
            (0.78, 0.83),
            (1.10, 0.76),
            (1.18, 0.71),
            (1.28, 0.68),
        ],
        z,
    )
}

pub(super) fn top_xs(z: f32) -> [f32; 19] {
    let w = width(z);
    let outer = if w >= 0.84 - 0.0001 {
        [w - 0.10, w - 0.06, w - 0.04, w - 0.02, w - 0.01]
    } else {
        let s = w - 0.70;
        [
            0.70 + s * 0.20,
            0.70 + s * 0.40,
            0.70 + s * 0.60,
            0.70 + s * 0.80,
            0.70 + s * 0.92,
        ]
    };
    [
        0.0,
        0.14,
        0.28,
        0.36,
        0.43,
        0.52,
        0.56,
        0.60,
        0.64,
        0.68,
        0.70,
        outer[0],
        outer[1],
        outer[2],
        outer[3],
        outer[4],
        w - 0.004,
        w - 0.001,
        w,
    ]
}

pub(super) fn top_y(x: f32, z: f32) -> f32 {
    let x = x.abs();
    let w = width(z);
    let center = center_y(z);
    let shoulder = shoulder_y(z);
    let xs = top_xs(z);
    let ys = [
        center,
        center + 0.002,
        center + 0.004,
        center + 0.002,
        center - 0.002,
        center,
        (center + shoulder) * 0.5 + 0.002,
        shoulder + 0.005,
        shoulder + 0.008,
        shoulder + 0.006,
        shoulder + 0.004,
        shoulder,
        shoulder - 0.006,
        shoulder - 0.01,
        shoulder - 0.02,
        shoulder - 0.03,
        shoulder - 0.038,
        shoulder - 0.0395,
        shoulder - 0.04,
    ];
    if x >= w {
        return ys[18];
    }
    for i in 0..xs.len() - 1 {
        if x <= xs[i + 1] {
            let slope = |j: usize| {
                if j == 0 || j + 1 == xs.len() {
                    return 0.0;
                }
                let a = (ys[j] - ys[j - 1]) / (xs[j] - xs[j - 1]);
                let b = (ys[j + 1] - ys[j]) / (xs[j + 1] - xs[j]);
                if a * b <= 0.0 {
                    0.0
                } else {
                    2.0 * a * b / (a + b)
                }
            };
            let h = xs[i + 1] - xs[i];
            let t = (x - xs[i]) / h;
            let t2 = t * t;
            let t3 = t2 * t;
            return (2.0 * t3 - 3.0 * t2 + 1.0) * ys[i]
                + (t3 - 2.0 * t2 + t) * h * slope(i)
                + (-2.0 * t3 + 3.0 * t2) * ys[i + 1]
                + (t3 - t2) * h * slope(i + 1);
        }
    }
    ys[18]
}

fn top_point(side: f32, x: f32, z: f32) -> V {
    [side * x, top_y(x, z), z]
}

fn nose_radius(x: f32, radius: f32) -> f32 {
    1.18 + 0.10 * (1.0 - (x.abs() / radius).powi(2)).max(0.0).sqrt()
}

fn nose_top_z(x: f32, direction: f32) -> f32 {
    direction * nose_radius(x, 0.84)
}

fn nose_fillet(x: f32) -> (f32, f32) {
    let t = (1.0 - (x.abs() / 0.84).powi(4)).max(0.0);
    (0.020 * t, 0.025 * t)
}

pub(super) fn nose_z(x: f32, _y: f32, direction: f32) -> f32 {
    direction * nose_radius(x, 0.84)
}

fn nose_x(x: f32, _y: f32, _direction: f32) -> f32 {
    x
}

pub(super) fn arch_half(radius: f32) -> f32 {
    radius / BODY_Z_SCALE * (1.0 - ((0.32 * BODY_Y_SCALE - WHEEL_Y) / radius).powi(2)).sqrt()
}

fn wheel_distance(z: f32) -> f32 {
    (z - WHEEL_Z).abs().min((z + WHEEL_Z).abs())
}

fn lower_y(z: f32) -> f32 {
    let authored = wheel_distance(z);
    let distance = authored * BODY_Z_SCALE;
    if authored <= arch_half(ARCH_OUTER) {
        (WHEEL_Y + (ARCH_OUTER * ARCH_OUTER - distance * distance).sqrt()) / BODY_Y_SCALE
    } else {
        0.32
    }
}

pub(super) fn inner_arch_y(z: f32) -> f32 {
    let authored = wheel_distance(z);
    let distance = authored * BODY_Z_SCALE;
    if authored <= arch_half(ARCH_INNER) {
        (WHEEL_Y + (ARCH_INNER * ARCH_INNER - distance * distance).sqrt()) / BODY_Y_SCALE
    } else {
        0.32
    }
}

fn flare(z: f32) -> f32 {
    if z.abs() >= 1.18 {
        return 0.0;
    }
    let d = wheel_distance(z);
    0.012 * (1.0 - (d / (0.46 / BODY_Z_SCALE)).min(1.0))
}

fn bottom_inset(z: f32) -> f32 {
    0.02 * (1.0 - ((z.abs() - 1.10) / 0.08).clamp(0.0, 1.0))
}

pub(super) fn side_point(side: f32, z: f32, t: f32) -> V {
    let w = width(z);
    let top = top_y(w, z);
    let bottom = lower_y(z);
    let shoulder = 0.012 * (1.0 - ((z.abs() - 1.10) / 0.08).clamp(0.0, 1.0)) + flare(z);
    let x = if t <= 0.0 {
        w
    } else if t <= 0.18 {
        w + shoulder * (t / 0.18).sqrt()
    } else if t <= 0.28 {
        w + shoulder
    } else if t <= 0.68 {
        w + shoulder * (1.0 - (t - 0.28) / 0.40 * 0.45)
    } else {
        let base = w + shoulder * 0.55;
        base + (w - bottom_inset(z) - base) * (t - 0.68) / 0.32
    };
    [side * x, top + (bottom - top) * t, z]
}

pub(super) fn stations() -> Vec<f32> {
    let mut zs = Vec::new();
    for i in -16..=16 {
        zs.push(i as f32 * 0.08);
    }
    zs.extend([
        -1.18,
        -1.17,
        -1.10,
        -1.08,
        -0.48,
        -0.42,
        -0.38,
        0.38,
        0.42,
        0.48,
        1.08,
        1.10,
        1.17,
        1.18,
        -WHEEL_Z - arch_half(ARCH_INNER),
        -WHEEL_Z + arch_half(ARCH_INNER),
        WHEEL_Z - arch_half(ARCH_INNER),
        WHEEL_Z + arch_half(ARCH_INNER),
    ]);
    for wheel_z in [-WHEEL_Z, WHEEL_Z] {
        for i in 0..=ARCH_SEGMENTS {
            let t = i as f32 / ARCH_SEGMENTS as f32;
            zs.push(wheel_z - arch_half(ARCH_OUTER) + 2.0 * arch_half(ARCH_OUTER) * t);
        }
    }
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zs.dedup_by(|a, b| (*a - *b).abs() < 0.00001);
    zs
}

fn top_part(z: f32, x: f32, side: f32) -> &'static str {
    if z >= 0.48 && x < 0.64 {
        return "hood";
    }
    if z <= -0.48 && x < 0.64 {
        return "rear_deck";
    }
    if z > 0.38 && z < 1.18 && x >= 0.64 {
        return if side > 0.0 {
            "fender_front_left"
        } else {
            "fender_front_right"
        };
    }
    if z < -0.38 && z > -1.18 && x >= 0.64 {
        return if side > 0.0 {
            "fender_rear_left"
        } else {
            "fender_rear_right"
        };
    }
    if z >= 1.18 {
        return "front_bumper";
    }
    if z <= -1.18 {
        return "rear_bumper";
    }
    "body_central_shell"
}

fn side_part(z: f32, side: f32) -> &'static str {
    if z >= 1.18 {
        return "front_bumper";
    }
    if z <= -1.18 {
        return "rear_bumper";
    }
    if z > 0.38 {
        return if side > 0.0 {
            "fender_front_left"
        } else {
            "fender_front_right"
        };
    }
    if z < -0.38 {
        return if side > 0.0 {
            "fender_rear_left"
        } else {
            "fender_rear_right"
        };
    }
    if side > 0.0 {
        "door_left"
    } else {
        "door_right"
    }
}

fn shell(parts: &mut [Part]) {
    let zs = stations();
    for pair in zs.windows(2) {
        let (z0, z1) = (pair[0], pair[1]);
        if z0 >= 1.18 || z1 <= -1.18 {
            continue;
        }
        let mid = (z0 + z1) * 0.5;
        for side in [-1.0_f32, 1.0] {
            let x0 = top_xs(z0);
            let x1 = top_xs(z1);
            for k in 0..x0.len() - 1 {
                if mid > -0.48 && mid < 0.48 && x0[k + 1] <= 0.70 + 0.0001 {
                    continue;
                }
                let a = top_point(side, x0[k], z0);
                let b = top_point(side, x0[k + 1], z0);
                let c = top_point(side, x1[k + 1], z1);
                let d = top_point(side, x1[k], z1);
                let x = (x0[k] + x0[k + 1] + x1[k] + x1[k + 1]) * 0.25;
                surface::quad(
                    part(parts, top_part(mid, x, side)),
                    [a, b, c, d],
                    Material::Paint,
                    [0.0, 1.0, 0.0],
                );
            }
            let rows = [0.0, 0.08, 0.18, 0.28, 0.48, 0.68, 0.84, 1.0];
            for k in 0..rows.len() - 1 {
                let a = side_point(side, z0, rows[k]);
                let b = side_point(side, z1, rows[k]);
                let c = side_point(side, z1, rows[k + 1]);
                let d = side_point(side, z0, rows[k + 1]);
                surface::quad(
                    part(parts, side_part(mid, side)),
                    [a, b, c, d],
                    Material::Paint,
                    [side, 0.0, 0.0],
                );
            }
        }
    }
    // The cockpit is a real opening: its inner walls and end bulkheads meet the shoulder edges.
    for side in [-1.0_f32, 1.0] {
        for pair in zs.windows(2) {
            let (z0, z1) = (pair[0], pair[1]);
            if z0 < -0.48 || z1 > 0.48 {
                continue;
            }
            let a = [side * 0.70, 0.42, z0];
            let b = [side * 0.70, 0.42, z1];
            let c = top_point(side, 0.70, z1);
            let d = top_point(side, 0.70, z0);
            surface::quad(
                part(parts, "body_central_shell"),
                [a, b, c, d],
                Material::PaintDark,
                [-side, 0.0, 0.0],
            );
        }
    }
    for z in [-0.48, 0.48] {
        let xs = [
            -0.70, -0.65, -0.64, -0.62, -0.52, -0.28, 0.0, 0.28, 0.52, 0.62, 0.64, 0.65, 0.70,
        ];
        for pair in xs.windows(2) {
            let (x0, x1) = (pair[0], pair[1]);
            let top0 = top_y(x0, z);
            let top1 = top_y(x1, z);
            let lower = if z > 0.0 && x0 >= -0.65 && x1 <= 0.65 {
                0.68
            } else if z < 0.0 && x0 >= -0.62 && x1 <= 0.62 {
                0.69
            } else {
                0.42
            };
            if lower > 0.42 {
                surface::quad(
                    part(parts, "body_central_shell"),
                    [[x0, 0.42, z], [x1, 0.42, z], [x1, lower, z], [x0, lower, z]],
                    Material::PaintDark,
                    [0.0, 0.0, -z.signum()],
                );
            }
            if top0 > lower && top1 > lower && !(z > 0.0 && lower > 0.42) {
                surface::quad(
                    part(parts, "body_central_shell"),
                    [[x0, lower, z], [x1, lower, z], [x1, top1, z], [x0, top0, z]],
                    Material::PaintDark,
                    [0.0, 0.0, -z.signum()],
                );
            }
        }
    }
}

fn under_width(z: f32) -> f32 {
    let z = z.abs();
    let inner = WHEEL_Z - arch_half(ARCH_OUTER);
    let outer = WHEEL_Z + arch_half(ARCH_OUTER);
    if z <= inner {
        return 0.74;
    }
    if z <= inner + 0.08 {
        return smooth(0.74, 0.60, (z - inner) / 0.08);
    }
    if z <= 1.00 {
        return 0.60;
    }
    if z <= outer {
        return smooth(
            0.60,
            width(outer) - bottom_inset(outer),
            (z - 1.00) / (outer - 1.00),
        );
    }
    width(z) - bottom_inset(z)
}

fn chassis(parts: &mut [Part]) {
    let inner = WHEEL_Z - arch_half(ARCH_OUTER);
    let outer = WHEEL_Z + arch_half(ARCH_OUTER);
    let mut zs = vec![
        -1.18, -outer, -1.10, -1.08, -1.00, -0.48, -0.42, -inner, -0.38, 0.0, 0.38, inner, 0.42,
        0.48, 1.00, 1.08, 1.10, outer, 1.18,
    ];
    zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zs.dedup_by(|a, b| (*a - *b).abs() < 0.00001);
    let rings = zs
        .iter()
        .map(|&z| {
            let w = under_width(z);
            let c = if z.abs() >= outer {
                0.0
            } else {
                smooth(0.045, 0.0, (z.abs() - 1.00) / (outer - 1.00))
            };
            let bottom = if z.abs() >= outer {
                0.32
            } else {
                smooth(0.29, 0.32, (z.abs() - 1.00) / (outer - 1.00))
            };
            let top = if z.abs() >= 1.18 {
                0.34
            } else if z.abs() >= 1.08 {
                smooth(0.39, 0.34, (z.abs() - 1.08) / 0.10)
            } else {
                0.39
            };
            let edge = (top - bottom) * 0.25;
            vec![
                [-w + c, bottom, z],
                [w - c, bottom, z],
                [w, bottom + edge, z],
                [w, top - edge, z],
                [w - c, top, z],
                [-w + c, top, z],
                [-w, top - edge, z],
                [-w, bottom + edge, z],
            ]
        })
        .collect::<Vec<_>>();
    surface::loft_rings(
        part(parts, "chassis_undertray"),
        &rings,
        Material::Underbody,
        false,
    );
    for direction in [-1.0_f32, 1.0] {
        nose_under(parts, direction);
    }
}

fn nose_under(parts: &mut [Part], direction: f32) {
    let xs = top_xs(direction * 1.18);
    for side in [-1.0_f32, 1.0] {
        for pair in xs.windows(2) {
            let (x0, x1) = (pair[0], pair[1]);
            for t in [0.0, 0.5] {
                let z0 = direction * (1.18 + (nose_radius(x0, 0.84) - 1.18) * t);
                let z1 = direction * (1.18 + (nose_radius(x0, 0.84) - 1.18) * (t + 0.5));
                let z2 = direction * (1.18 + (nose_radius(x1, 0.84) - 1.18) * (t + 0.5));
                let z3 = direction * (1.18 + (nose_radius(x1, 0.84) - 1.18) * t);
                surface::quad(
                    part(parts, "chassis_undertray"),
                    [
                        [side * x0, 0.32, z0],
                        [side * x1, 0.32, z3],
                        [side * x1, 0.32, z2],
                        [side * x0, 0.32, z1],
                    ],
                    Material::Underbody,
                    [0.0, -1.0, 0.0],
                );
            }
        }
    }
}

fn nose_top(parts: &mut [Part], direction: f32) {
    let name = if direction > 0.0 {
        "front_bumper"
    } else {
        "rear_bumper"
    };
    let xs = top_xs(direction * 1.18);
    for side in [-1.0_f32, 1.0] {
        for pair in xs.windows(2) {
            let (x0, x1) = (pair[0], pair[1]);
            let end0 = nose_radius(x0, 0.84) - nose_fillet(x0).0;
            let end1 = nose_radius(x1, 0.84) - nose_fillet(x1).0;
            for t in [0.0, 0.5] {
                let z0 = direction * (1.18 + (end0 - 1.18) * t);
                let z1 = direction * (1.18 + (end0 - 1.18) * (t + 0.5));
                let z2 = direction * (1.18 + (end1 - 1.18) * (t + 0.5));
                let z3 = direction * (1.18 + (end1 - 1.18) * t);
                surface::quad(
                    part(parts, name),
                    [
                        [side * x0, top_y(x0, z0), z0],
                        [side * x1, top_y(x1, z3), z3],
                        [side * x1, top_y(x1, z2), z2],
                        [side * x0, top_y(x0, z1), z1],
                    ],
                    Material::Paint,
                    [0.0, 1.0, 0.0],
                );
            }
        }
    }
}

fn nose_lip(parts: &mut [Part], direction: f32) {
    let name = if direction > 0.0 {
        "front_bumper"
    } else {
        "rear_bumper"
    };
    let xs = top_xs(direction * 1.18);
    let point = |x: f32, t: f32| {
        let (depth, drop) = nose_fillet(x);
        let front = nose_top_z(x, direction);
        let top = front - direction * depth;
        let top_y = top_y(x, top);
        let front_y = top_y_at_front(x, direction) - drop;
        let slope = (top_y_at_front(x, direction) - top_y) / depth.max(0.00001);
        let p0 = [x, top_y, top];
        let p1 = [
            x,
            top_y + slope * depth * 0.5,
            top + direction * depth * 0.5,
        ];
        let p2 = [x, front_y + drop * 0.5, front];
        let p3 = [x, front_y, front];
        let u = 1.0 - t;
        [
            x,
            u * u * u * p0[1]
                + 3.0 * u * u * t * p1[1]
                + 3.0 * u * t * t * p2[1]
                + t * t * t * p3[1],
            u * u * u * p0[2]
                + 3.0 * u * u * t * p1[2]
                + 3.0 * u * t * t * p2[2]
                + t * t * t * p3[2],
        ]
    };
    for side in [-1.0_f32, 1.0] {
        for pair in xs.windows(2) {
            let (x0, x1) = (pair[0], pair[1]);
            for t in [0.0, 0.25, 0.5, 0.75] {
                let a = point(side * x0, t);
                let b = point(side * x1, t);
                let c = point(side * x1, t + 0.25);
                let d = point(side * x0, t + 0.25);
                surface::quad(
                    part(parts, name),
                    [a, b, c, d],
                    Material::Paint,
                    [0.0, 1.0, direction],
                );
            }
        }
    }
}

fn top_y_at_front(x: f32, direction: f32) -> f32 {
    top_y(x, nose_top_z(x, direction))
}

fn axles(parts: &mut [Part]) {
    for (name, z) in [("axle_front", WHEEL_Z), ("axle_rear", -WHEEL_Z)] {
        let p = part(parts, name);
        cylinder(
            p,
            [-WHEEL_X, WHEEL_Y_AUTHORED, z],
            [WHEEL_X, WHEEL_Y_AUTHORED, z],
            0.035,
            16,
            Material::MetalDark,
        );
        bevel_box(
            p,
            [-0.13, 0.275, z - 0.09],
            [0.13, 0.34, z + 0.09],
            0.025,
            Material::Underbody,
        );
        for side in [-1.0_f32, 1.0] {
            for offset in [-0.18, 0.18] {
                surface::tube(
                    p,
                    &[
                        [side * 0.50, 0.34, z + offset],
                        [side * 0.66, 0.31, z + offset * 0.45],
                        [side * 0.74, WHEEL_Y_AUTHORED, z],
                    ],
                    0.019,
                    10,
                    Material::MetalDark,
                );
            }
        }
    }
}

fn fascia(parts: &mut [Part], direction: f32) {
    let name = if direction > 0.0 {
        "front_bumper"
    } else {
        "rear_bumper"
    };
    let positive = top_xs(direction * 1.18);
    let mut xs = positive
        .iter()
        .skip(1)
        .rev()
        .map(|x| -x)
        .collect::<Vec<_>>();
    xs.extend(positive);
    let mut levels = vec![
        0.32, 0.35, 0.36, 0.38, 0.43, 0.45, 0.50, 0.56, 0.60, 0.64, 0.68,
    ];
    // Match every shoulder row at the bumper corner. The side and fascia then share
    // complete edges, so their normals can blend without a visible join.
    let corner_top = top_y(0.84, 1.18);
    for t in [0.08, 0.18, 0.28, 0.48, 0.68, 0.84] {
        levels.push(corner_top + (0.32 - corner_top) * t);
    }
    levels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    levels.dedup_by(|a, b| (*a - *b).abs() < 0.00001);
    let point = |x: f32, y: f32| {
        let x = nose_x(x, y, direction);
        [x, y, nose_z(x, y, direction)]
    };
    for pair in xs.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let top0 = top_y_at_front(x0, direction) - nose_fillet(x0).1;
        let top1 = top_y_at_front(x1, direction) - nose_fillet(x1).1;
        for j in 0..levels.len() - 1 {
            let y0a = levels[j].min(top0);
            let y1a = levels[j + 1].min(top0);
            let y0b = levels[j].min(top1);
            let y1b = levels[j + 1].min(top1);
            let ym = (y0a + y1a + y0b + y1b) * 0.25;
            let material = if ym < 0.35 {
                Material::Bumper
            } else {
                Material::Paint
            };
            surface::quad(
                part(parts, name),
                [
                    point(x0, y0a),
                    point(x1, y0b),
                    point(x1, y1b),
                    point(x0, y1a),
                ],
                material,
                [0.0, 0.0, direction],
            );
        }
    }
    splitter(parts, name, direction);
    if direction < 0.0 {
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.53;
            let z = nose_z(x, 0.35, -1.0);
            cylinder(
                part(parts, name),
                [x, 0.35, z + 0.08],
                [x, 0.35, z - 0.045],
                0.060,
                20,
                Material::MetalDark,
            );
            ring(
                part(parts, name),
                [x, 0.35, z - 0.040],
                [0.0, 0.0, -1.0],
                [1.0, 0.0, 0.0],
                0.040,
                0.060,
                0.012,
                20,
                Material::Metal,
            );
        }
    }
}

fn splitter(parts: &mut [Part], name: &'static str, direction: f32) {
    let xs = [-0.72, -0.60, -0.43, -0.30, 0.0, 0.30, 0.43, 0.60, 0.72];
    for pair in xs.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let f0 = nose_z(x0, 0.32, direction) + direction * 0.02;
        let f1 = nose_z(x1, 0.32, direction) + direction * 0.02;
        let b0 = f0 - direction * 0.06;
        let b1 = f1 - direction * 0.06;
        let a = [x0, 0.30, f0];
        let b = [x1, 0.30, f1];
        let c = [x1, 0.35, f1];
        let d = [x0, 0.35, f0];
        let e = [x0, 0.30, b0];
        let f = [x1, 0.30, b1];
        let g = [x1, 0.35, b1];
        let h = [x0, 0.35, b0];
        surface::quad(
            part(parts, name),
            [a, b, c, d],
            Material::Bumper,
            [0.0, 0.0, direction],
        );
        surface::quad(
            part(parts, name),
            [e, h, g, f],
            Material::Bumper,
            [0.0, 0.0, -direction],
        );
        surface::quad(
            part(parts, name),
            [e, f, b, a],
            Material::Bumper,
            [0.0, -1.0, 0.0],
        );
        surface::quad(
            part(parts, name),
            [d, c, g, h],
            Material::Bumper,
            [0.0, 1.0, 0.0],
        );
        if x0 == -0.72 {
            surface::quad(
                part(parts, name),
                [e, a, d, h],
                Material::Bumper,
                [-1.0, 0.0, 0.0],
            );
        }
        if x1 == 0.72 {
            surface::quad(
                part(parts, name),
                [f, g, c, b],
                Material::Bumper,
                [1.0, 0.0, 0.0],
            );
        }
    }
}

fn recess(part: &mut Part, x0: f32, x1: f32, y0: f32, y1: f32, direction: f32, material: Material) {
    surface::panel(
        part,
        &[[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        |x, y| nose_z(x, y, direction) + direction * 0.006,
        0.025,
        direction,
        material,
    );
}

fn inset_panel(
    part: &mut Part,
    outline: &[[f32; 2]],
    direction: f32,
    offset: f32,
    depth: f32,
    material: Material,
) {
    surface::panel(
        part,
        outline,
        |x, y| nose_z(x, y, direction) + direction * offset,
        depth,
        direction,
        material,
    );
}

fn grille(parts: &mut [Part]) {
    let p = part(parts, "front_grille");
    inset_panel(
        p,
        &[
            [-0.32, 0.43],
            [0.32, 0.43],
            [0.30, 0.48],
            [0.28, 0.60],
            [-0.28, 0.60],
            [-0.30, 0.48],
        ],
        1.0,
        0.006,
        0.025,
        Material::Trim,
    );
    for i in 0..7 {
        let x = -0.245 + i as f32 * 0.0815;
        inset_panel(
            p,
            &[
                [x - 0.005, 0.45],
                [x + 0.005, 0.45],
                [x + 0.005, 0.585],
                [x - 0.005, 0.585],
            ],
            1.0,
            0.012,
            0.010,
            Material::MetalDark,
        );
    }
    for y in [0.48, 0.53, 0.58] {
        inset_panel(
            p,
            &[
                [-0.275, y - 0.003],
                [0.275, y - 0.003],
                [0.275, y + 0.003],
                [-0.275, y + 0.003],
            ],
            1.0,
            0.012,
            0.010,
            Material::MetalDark,
        );
    }
}

fn intakes(parts: &mut [Part]) {
    let p = part(parts, "front_lower_intake");
    for side in [-1.0_f32, 1.0] {
        let outline =
            [[0.43, 0.36], [0.68, 0.36], [0.66, 0.45], [0.45, 0.45]].map(|[x, y]| [side * x, y]);
        inset_panel(p, &outline, 1.0, 0.006, 0.025, Material::Trim);
        for y in [0.38, 0.405, 0.43] {
            let outline = [
                [0.45, y - 0.003],
                [0.66, y - 0.003],
                [0.66, y + 0.003],
                [0.45, y + 0.003],
            ]
            .map(|[x, y]| [side * x, y]);
            inset_panel(p, &outline, 1.0, 0.012, 0.010, Material::MetalDark);
        }
    }
}

fn light_outline(side: f32, direction: f32) -> Vec<[f32; 2]> {
    let outline = if direction > 0.0 {
        [
            [0.40, 0.60],
            [0.68, 0.64],
            [0.75, 0.60],
            [0.73, 0.55],
            [0.47, 0.53],
            [0.40, 0.55],
        ]
    } else {
        [
            [0.40, 0.60],
            [0.68, 0.63],
            [0.75, 0.59],
            [0.73, 0.54],
            [0.47, 0.53],
            [0.40, 0.55],
        ]
    };
    outline.iter().map(|&[x, y]| [side * x, y]).collect()
}

fn inset_outline(outline: &[[f32; 2]], factor: f32) -> Vec<[f32; 2]> {
    let center = outline
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
    let center = [
        center[0] / outline.len() as f32,
        center[1] / outline.len() as f32,
    ];
    outline
        .iter()
        .map(|&[x, y]| {
            [
                center[0] + (x - center[0]) * factor,
                center[1] + (y - center[1]) * factor,
            ]
        })
        .collect()
}

fn lights(parts: &mut [Part], direction: f32) {
    for (name, side) in if direction > 0.0 {
        [("front_light_left", 1.0), ("front_light_right", -1.0)]
    } else {
        [("rear_light_left", 1.0), ("rear_light_right", -1.0)]
    } {
        let p = part(parts, name);
        let outline = light_outline(side, direction);
        let front = |x: f32, y: f32| nose_z(x, y, direction) + direction * 0.006;
        surface::panel(p, &outline, front, 0.035, direction, Material::LampHousing);
        let lens = inset_outline(&outline, 0.90);
        let lens_front = |x: f32, y: f32| front(x, y) + direction * 0.006;
        surface::panel(
            p,
            &lens,
            lens_front,
            0.008,
            direction,
            if direction > 0.0 {
                Material::Headlight
            } else {
                Material::Tail
            },
        );
        let strip = if direction > 0.0 {
            [[0.43, 0.605], [0.68, 0.635], [0.70, 0.620], [0.45, 0.590]]
        } else {
            [[0.43, 0.605], [0.68, 0.625], [0.70, 0.610], [0.45, 0.590]]
        };
        let strip = strip.map(|[x, y]| [side * x, y]);
        surface::panel(
            p,
            &strip,
            |x, y| front(x, y) + direction * 0.012,
            0.006,
            direction,
            if direction > 0.0 {
                Material::Drl
            } else {
                Material::Tail
            },
        );
        let indicator =
            [[0.70, 0.56], [0.735, 0.575], [0.72, 0.60], [0.69, 0.585]].map(|[x, y]| [side * x, y]);
        surface::panel(
            p,
            &indicator,
            |x, y| front(x, y) + direction * 0.010,
            0.005,
            direction,
            Material::Indicator,
        );
        if direction > 0.0 {
            for x in [0.51, 0.63] {
                let x = side * x;
                let y = 0.575;
                let z = front(x, y) + 0.009;
                ring(
                    p,
                    [x, y, z],
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0],
                    0.014,
                    0.023,
                    0.010,
                    16,
                    Material::MetalDark,
                );
                disk(
                    p,
                    [x, y, z + 0.005],
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0],
                    0.014,
                    16,
                    Material::Drl,
                );
            }
        }
    }
}

fn plates(parts: &mut [Part]) {
    for (name, direction, y) in [("front_plate", 1.0_f32, 0.395), ("rear_plate", -1.0, 0.505)] {
        let p = part(parts, name);
        if direction < 0.0 {
            recess(p, -0.28, 0.28, 0.43, 0.60, -1.0, Material::Trim);
        }
        let z = direction * 1.28;
        let z0 = (z - direction * 0.035).min(z + direction * 0.012);
        let z1 = (z - direction * 0.035).max(z + direction * 0.012);
        bevel_box(
            p,
            [-0.205, y - 0.045, z0],
            [0.205, y + 0.045, z1],
            0.015,
            Material::PlateBase,
        );
        plane(
            p,
            [0.0, y, z + direction * 0.014],
            [direction, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.36,
            0.075,
            Material::Plate,
        );
    }
}

fn arches(parts: &mut [Part]) {
    for (name, side, wheel_z) in [
        ("arch_front_left", 1.0, WHEEL_Z),
        ("arch_front_right", -1.0, WHEEL_Z),
        ("arch_rear_left", 1.0, -WHEEL_Z),
        ("arch_rear_right", -1.0, -WHEEL_Z),
    ] {
        let p = part(parts, name);
        let half = arch_half(ARCH_OUTER);
        for i in 0..ARCH_SEGMENTS {
            let z0 = wheel_z - half + 2.0 * half * i as f32 / ARCH_SEGMENTS as f32;
            let z1 = wheel_z - half + 2.0 * half * (i + 1) as f32 / ARCH_SEGMENTS as f32;
            let outer0 = side_point(side, z0, 1.0);
            let outer1 = side_point(side, z1, 1.0);
            let inner0 = [side * ARCH_X_IN, inner_arch_y(z0), z0];
            let inner1 = [side * ARCH_X_IN, inner_arch_y(z1), z1];
            let mid0 = [outer0[0] + (inner0[0] - outer0[0]) * 0.22, outer0[1], z0];
            let mid1 = [outer1[0] + (inner1[0] - outer1[0]) * 0.22, outer1[1], z1];
            surface::quad(
                p,
                [outer0, outer1, mid1, mid0],
                Material::Paint,
                [side, 0.15, 0.0],
            );
            surface::quad(
                p,
                [mid0, mid1, inner1, inner0],
                Material::Arch,
                [-side, 0.1, 0.0],
            );
            let ix0 = side * (under_width(z0) - 0.045).min(0.70);
            let ix1 = side * (under_width(z1) - 0.045).min(0.70);
            let a = [ix0, inner0[1], z0];
            let b = [ix1, inner1[1], z1];
            surface::quad(
                p,
                [a, b, inner1, inner0],
                Material::Underbody,
                [0.0, 1.0, 0.0],
            );
            let chassis_top = 0.39;
            if inner0[1] > chassis_top && inner1[1] > chassis_top {
                surface::quad(
                    p,
                    [[ix0, chassis_top, z0], [ix1, chassis_top, z1], b, a],
                    Material::Underbody,
                    [-side, 0.0, 0.0],
                );
            }
        }
    }
}

fn sills(parts: &mut [Part]) {
    let end = WHEEL_Z - arch_half(ARCH_OUTER);
    let zs = [
        -end, -0.48, -0.42, -0.38, -0.32, -0.24, -0.16, -0.08, 0.0, 0.08, 0.16, 0.24, 0.32, 0.38,
        0.42, 0.48, end,
    ];
    for (name, side) in [("sill_left", 1.0_f32), ("sill_right", -1.0)] {
        let p = part(parts, name);
        for pair in zs.windows(2) {
            let (z0, z1) = (pair[0], pair[1]);
            let a = [side * under_width(z0), 0.315, z0];
            let b = [side * under_width(z1), 0.315, z1];
            let c = side_point(side, z1, 1.0);
            let d = side_point(side, z0, 1.0);
            surface::quad(p, [a, b, c, d], Material::Paint, [0.0, -1.0, 0.0]);
        }
        for z in [-end, end] {
            let a = [side * under_width(z), 0.315, z];
            let b = side_point(side, z, 1.0);
            let d = [side * under_width(z), 0.365, z];
            surface::quad(p, [a, b, d, a], Material::Paint, [0.0, 0.0, -z.signum()]);
        }
    }
}

fn doors(parts: &mut [Part]) {
    for (name, side) in [("door_left", 1.0_f32), ("door_right", -1.0)] {
        let p = part(parts, name);
        let zs = [-0.23, -0.18, -0.13, -0.08];
        for pair in zs.windows(2) {
            let (z0, z1) = (pair[0], pair[1]);
            let a = [side * (width(z0) - 0.008), 0.65, z0];
            let b = [side * (width(z1) - 0.008), 0.65, z1];
            let c = [side * (width(z1) + 0.014), 0.665, z1];
            let d = [side * (width(z0) + 0.014), 0.665, z0];
            let e = [side * (width(z0) + 0.014), 0.68, z0];
            let f = [side * (width(z1) + 0.014), 0.68, z1];
            let g = [side * (width(z0) - 0.008), 0.68, z0];
            let h = [side * (width(z1) - 0.008), 0.68, z1];
            surface::quad(p, [a, b, c, d], Material::PaintDark, [0.0, -1.0, 0.0]);
            surface::quad(p, [d, c, f, e], Material::PaintDark, [side, 0.0, 0.0]);
            surface::quad(p, [e, f, h, g], Material::PaintDark, [0.0, 1.0, 0.0]);
            surface::quad(p, [a, g, h, b], Material::PaintDark, [-side, 0.0, 0.0]);
        }
        for z in [-0.23, -0.08] {
            let a = [side * (width(z) - 0.008), 0.65, z];
            let b = [side * (width(z) + 0.014), 0.665, z];
            let c = [side * (width(z) + 0.014), 0.68, z];
            let d = [side * (width(z) - 0.008), 0.68, z];
            surface::quad(
                p,
                [a, b, c, d],
                Material::PaintDark,
                [0.0, 0.0, -z.signum()],
            );
        }
        let z0 = -0.20;
        let z1 = -0.11;
        let a = [side * (width(z0) + 0.016), 0.666, z0];
        let b = [side * (width(z1) + 0.016), 0.666, z1];
        let c = [side * (width(z1) + 0.016), 0.674, z1];
        let d = [side * (width(z0) + 0.016), 0.674, z0];
        let e = [side * (width(z0) + 0.011), 0.666, z0];
        let f = [side * (width(z1) + 0.011), 0.666, z1];
        let g = [side * (width(z1) + 0.011), 0.674, z1];
        let h = [side * (width(z0) + 0.011), 0.674, z0];
        surface::quad(p, [a, b, c, d], Material::Metal, [side, 0.0, 0.0]);
        surface::quad(p, [e, h, g, f], Material::Metal, [-side, 0.0, 0.0]);
        surface::quad(p, [e, f, b, a], Material::Metal, [0.0, -1.0, 0.0]);
        surface::quad(p, [d, c, g, h], Material::Metal, [0.0, 1.0, 0.0]);
    }
}

fn hood_details(parts: &mut [Part]) {
    let p = part(parts, "hood_vents");
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.43;
        for j in 0..4 {
            let z = 0.78 + j as f32 * 0.028;
            let a = [x - 0.075, top_y(x - 0.075, z - 0.006) + 0.004, z - 0.006];
            let b = [x + 0.075, top_y(x + 0.075, z - 0.006) + 0.004, z - 0.006];
            let c = [x + 0.075, top_y(x + 0.075, z + 0.006) + 0.004, z + 0.006];
            let d = [x - 0.075, top_y(x - 0.075, z + 0.006) + 0.004, z + 0.006];
            let e = [a[0], a[1] - 0.012, a[2]];
            let f = [b[0], b[1] - 0.012, b[2]];
            let g = [c[0], c[1] - 0.012, c[2]];
            let h = [d[0], d[1] - 0.012, d[2]];
            surface::quad(p, [a, b, c, d], Material::Trim, [0.0, 1.0, 0.0]);
            surface::quad(p, [e, h, g, f], Material::Trim, [0.0, -1.0, 0.0]);
            surface::quad(p, [e, f, b, a], Material::Trim, [0.0, 0.0, -1.0]);
            surface::quad(p, [h, d, c, g], Material::Trim, [0.0, 0.0, 1.0]);
            surface::quad(p, [e, a, d, h], Material::Trim, [-1.0, 0.0, 0.0]);
            surface::quad(p, [f, g, c, b], Material::Trim, [1.0, 0.0, 0.0]);
        }
    }
}

fn frame(parts: &mut [Part]) {
    let p = part(parts, "cabin_open_frame");
    for side in [-1.0_f32, 1.0] {
        let base = top_point(side, 0.70, 0.48);
        let front = [
            base,
            [side * 0.69, 0.91, 0.40],
            [side * 0.64, 1.10, 0.32],
            [side * 0.61, 1.18, 0.28],
        ];
        surface::tube(p, &front, 0.028, 12, Material::Paint);
        let rear_base = top_point(side, 0.70, -0.48);
        let rear = [
            rear_base,
            [side * 0.67, 0.91, -0.51],
            [side * 0.62, 1.08, -0.54],
        ];
        surface::tube(p, &rear, 0.026, 12, Material::Paint);
    }
    surface::tube(
        p,
        &[
            [-0.61, 1.18, 0.28],
            [-0.30, 1.19, 0.28],
            [0.0, 1.20, 0.28],
            [0.30, 1.19, 0.28],
            [0.61, 1.18, 0.28],
        ],
        0.028,
        12,
        Material::Paint,
    );
    surface::tube(
        p,
        &[
            [-0.62, 1.08, -0.54],
            [-0.30, 1.10, -0.54],
            [0.0, 1.11, -0.54],
            [0.30, 1.10, -0.54],
            [0.62, 1.08, -0.54],
        ],
        0.026,
        12,
        Material::PaintDark,
    );
}

fn mirrors(parts: &mut [Part]) {
    for (name, side) in [("mirror_left", 1.0_f32), ("mirror_right", -1.0)] {
        let p = part(parts, name);
        surface::tube(
            p,
            &[
                [side * 0.69, 0.91, 0.40],
                [side * 0.82, 0.93, 0.38],
                [side * 0.91, 0.94, 0.36],
            ],
            0.022,
            12,
            Material::PaintDark,
        );
        surface::tube(
            p,
            &[
                top_point(side, 0.76, 0.40),
                [side * 0.84, 0.88, 0.39],
                [side * 0.91, 0.94, 0.36],
            ],
            0.014,
            10,
            Material::PaintDark,
        );
        bevel_box(
            p,
            [side.min(0.0) * 0.99 + side.max(0.0) * 0.88, 0.88, 0.29],
            [side.max(0.0) * 0.99 + side.min(0.0) * 0.88, 0.99, 0.43],
            0.025,
            Material::Paint,
        );
        plane(
            p,
            [side * 0.935, 0.935, 0.288],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.075,
            0.055,
            Material::Metal,
        );
    }
}
