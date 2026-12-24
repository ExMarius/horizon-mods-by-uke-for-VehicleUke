use super::*;
use std::collections::{HashMap, HashSet};

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.0002, "{a} != {b}");
}
fn close_v(a: V, b: V) {
    for (a, b) in a.into_iter().zip(b) {
        close(a, b);
    }
}
fn part(name: &str) -> &Part {
    model()
        .parts
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("missing {name}"))
}
fn minmax(p: &Part) -> [V; 2] {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for f in &p.faces {
        for v in f.points {
            for i in 0..3 {
                lo[i] = lo[i].min(v[i]);
                hi[i] = hi[i].max(v[i]);
            }
        }
    }
    [lo, hi]
}
fn has_vertex(p: &Part, point: V) -> bool {
    p.faces.iter().any(|f| {
        f.points
            .iter()
            .any(|v| v.iter().zip(point).all(|(a, b)| (a - b).abs() < 0.0002))
    })
}
fn key(v: V) -> [i32; 3] {
    v.map(|x| (x * 100_000.0).round() as i32)
}
fn edge(a: V, b: V) -> ([i32; 3], [i32; 3]) {
    let (a, b) = (key(a), key(b));
    if a < b { (a, b) } else { (b, a) }
}
fn edges(p: &Part) -> HashSet<([i32; 3], [i32; 3])> {
    let mut out = HashSet::new();
    for f in &p.faces {
        if !matches!(f.material, Material::Paint | Material::PaintLight) {
            continue;
        }
        for i in 0..4 {
            let a = f.points[i];
            let b = f.points[(i + 1) % 4];
            if key(a) != key(b) {
                out.insert(edge(a, b));
            }
        }
    }
    out
}
fn shared_at(a: &Part, b: &Part, side: f32, z: f32) -> usize {
    let a = edges(a);
    let b = edges(b);
    a.intersection(&b)
        .filter(|(p, q)| {
            p[2] == q[2]
                && (p[2] as f32 / 100_000.0 - z).abs() < 0.0002
                && p[0] as f32 * side > 0.0
                && q[0] as f32 * side > 0.0
        })
        .count()
}
fn inside_xz(p: [f32; 2], a: V, b: V, c: V) -> bool {
    let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let a = [a[0], a[2]];
    let b = [b[0], b[2]];
    let c = [c[0], c[2]];
    let signs = [cross(a, b, p), cross(b, c, p), cross(c, a, p)];
    signs.iter().all(|&s| s >= -0.00001) || signs.iter().all(|&s| s <= 0.00001)
}

#[test]
fn rotated_collision_extents_match_spawn_and_native_bounds() {
    assert_eq!(collision_extents(0.0), [COLLISION_X, COLLISION_Z]);
    assert_eq!(collision_extents(f32::NAN), [COLLISION_X, COLLISION_Z]);
    let swapped = collision_extents(90.0);
    close(swapped[0], COLLISION_Z);
    close(swapped[1], COLLISION_X);
    assert_eq!(collision_extents(45.0), collision_extents(-45.0));
    assert!(
        collision_extents(45.0)
            .into_iter()
            .all(|value| value > COLLISION_Z)
    );
}

#[test]
fn authored_components_are_named_unique_and_finite() {
    let m = model();
    assert!(m.parts.len() >= 50);
    assert_eq!(m.wheels.len(), 4);
    assert!(m.face_count() > 4000);
    let mut names = HashSet::new();
    for p in m.parts.iter().chain(m.wheels.iter().map(|w| &w.part)) {
        assert!(names.insert(p.name), "duplicate {}", p.name);
        assert!(!p.faces.is_empty(), "{}", p.name);
        for face in &p.faces {
            assert!(face.points.into_iter().flatten().all(f32::is_finite));
            assert!(face.uv.iter().all(|v| v.is_finite()));
            assert!(face.area() > 1e-9);
            assert!(length(face.normal()) > 0.99);
        }
    }
    for name in [
        "hood",
        "rear_deck",
        "front_grille",
        "front_plate",
        "rear_plate",
        "cabin_open_frame",
        "axle_front",
        "axle_rear",
        "interior_floor",
        "seat_driver",
        "seat_passenger",
        "dashboard",
        "instrument_cluster",
        "cockpit_display",
        "steering_wheel",
        "center_console",
        "gear_shifter",
        "handbrake",
        "pedals_driver",
        "footrest_passenger",
        "door_interior_left",
        "door_interior_right",
        "speedometer",
        "tachometer",
        "fuel_gauge",
    ] {
        assert!(!part(name).faces.is_empty(), "{name}");
    }
}

#[test]
fn cabin_has_no_glass_or_roof_geometry() {
    assert!(
        !Material::ALL
            .iter()
            .any(|m| m.name().contains("glass") || m.name().contains("window"))
    );
    for p in &model().parts {
        assert!(!p.name.contains("glass") && !p.name.contains("window"));
        for face in &p.faces {
            let xs = face.points.map(|p| p[0]);
            let ys = face.points.map(|p| p[1]);
            let zs = face.points.map(|p| p[2]);
            assert!(
                !(ys.iter().all(|&y| y > 0.88)
                    && xs.iter().all(|&x| x.abs() < 0.70)
                    && zs.iter().all(|&z| z.abs() < 0.45)
                    && zs.iter().fold(f32::NEG_INFINITY, |a, &z| a.max(z))
                        - zs.iter().fold(f32::INFINITY, |a, &z| a.min(z))
                        > 0.15
                    && xs.iter().fold(f32::NEG_INFINITY, |a, &x| a.max(x))
                        - xs.iter().fold(f32::INFINITY, |a, &x| a.min(x))
                        > 0.8),
                "cabin panel in {}",
                p.name
            );
        }
    }
    let frame = part("cabin_open_frame");
    assert!(frame.faces.iter().all(|f| matches!(
        f.material,
        Material::Paint | Material::PaintDark | Material::Trim
    )));
    assert!(
        frame
            .faces
            .iter()
            .filter(|f| f.points.iter().all(|p| p[1] > 1.10))
            .count()
            > 0
    );
}

#[test]
fn wheel_centers_radius_and_symmetric_local_geometry() {
    let m = model();
    for (w, (name, x, z)) in m.wheels.iter().zip([
        ("wheel_front_left", WHEEL_CENTER_X, WHEEL_CENTER_Z),
        ("wheel_front_right", -WHEEL_CENTER_X, WHEEL_CENTER_Z),
        ("wheel_rear_left", WHEEL_CENTER_X, -WHEEL_CENTER_Z),
        ("wheel_rear_right", -WHEEL_CENTER_X, -WHEEL_CENTER_Z),
    ]) {
        assert_eq!(w.name, name);
        close_v(w.center, [x, WHEEL_Y, z]);
        assert_eq!(w.part.name, name);
        let [lo, hi] = minmax(&w.part);
        close(lo[1], -WHEEL_RADIUS);
        close(hi[1], WHEEL_RADIUS);
        close(lo[2], -WHEEL_RADIUS);
        close(hi[2], WHEEL_RADIUS);
        assert!(lo[0] < -0.17 && hi[0] > 0.17);
        for f in &w.part.faces {
            for p in f.points {
                assert!(p[1].hypot(p[2]) <= WHEEL_RADIUS + 0.001);
            }
        }
    }
    let left = &m.wheels[0].part;
    let right = &m.wheels[1].part;
    assert_eq!(left.faces.len(), right.faces.len());
    for (a, b) in left.faces.iter().zip(&right.faces) {
        assert_eq!(a.material, b.material);
        for (i, p) in a.points.iter().enumerate() {
            close_v([-p[0], p[1], p[2]], b.points[3 - i]);
        }
    }
    assert!(WHEEL_CENTER_X - WHEEL_HALF_WIDTH > 0.60);
    assert!(WHEEL_Y - WHEEL_RADIUS < 0.001);
    assert!(WHEEL_SCALE > 1.0 && WHEEL_RADIUS > 0.30);
}

#[test]
fn wheel_spin_and_steering_pivots_are_local() {
    for wheel in &model().wheels {
        for face in &wheel.part.faces {
            for p in face.points {
                assert!(p[0].abs() <= WHEEL_HALF_WIDTH + 0.001);
                assert!(p[1].abs() <= WHEEL_RADIUS + 0.001);
                assert!(p[2].abs() <= WHEEL_RADIUS + 0.001);
            }
        }
    }
    close_v(rotate_x([0.0, 0.3, 0.0], PI / 2.0), [0.0, 0.0, 0.3]);
    close_v(rotate_y([0.0, 0.0, 1.0], PI / 2.0), [1.0, 0.0, 0.0]);
    close_v(rotate_y([0.0, 0.0, 1.0], -PI / 2.0), [-1.0, 0.0, 0.0]);
    for x in [-WHEEL_CENTER_X, WHEEL_CENTER_X] {
        for z in [-WHEEL_CENTER_Z, WHEEL_CENTER_Z] {
            close_v(
                add(
                    [x, WHEEL_Y, z],
                    rotate_y(rotate_x([0.0, 0.3, 0.0], PI / 2.0), PI / 2.0),
                ),
                [x + 0.3, WHEEL_Y, z],
            );
        }
    }
}

#[test]
fn arches_are_curved_open_and_clear_the_tires() {
    for (name, side, z) in [
        ("arch_front_left", 1.0, WHEEL_Z),
        ("arch_front_right", -1.0, WHEEL_Z),
        ("arch_rear_left", 1.0, -WHEEL_Z),
        ("arch_rear_right", -1.0, -WHEEL_Z),
    ] {
        let p = part(name);
        assert_eq!(
            p.faces
                .iter()
                .filter(|f| f.material == Material::Paint)
                .count(),
            ARCH_SEGMENTS
        );
        assert_eq!(
            p.faces
                .iter()
                .filter(|f| f.material == Material::Arch)
                .count(),
            ARCH_SEGMENTS
        );
        let half = exterior::arch_half(ARCH_OUTER);
        for i in 0..=ARCH_SEGMENTS {
            let station = z - half + 2.0 * half * i as f32 / ARCH_SEGMENTS as f32;
            let outer = exterior::side_point(side, station, 1.0);
            assert!(
                has_vertex(
                    p,
                    [
                        outer[0] * BODY_X_SCALE,
                        outer[1] * BODY_Y_SCALE,
                        outer[2] * BODY_Z_SCALE
                    ]
                ),
                "outer arch point missing in {name}: {station}"
            );
            assert!(
                has_vertex(
                    p,
                    [
                        side * ARCH_X_IN * BODY_X_SCALE,
                        exterior::inner_arch_y(station) * BODY_Y_SCALE,
                        station * BODY_Z_SCALE
                    ]
                ),
                "inner arch point missing in {name}: {station}"
            );
        }
        for f in &p.faces {
            for v in f.points {
                let d = (v[1] - WHEEL_Y).hypot(v[2] - z * BODY_Z_SCALE);
                if f.material == Material::Underbody {
                    if v[0].abs() >= 0.65 * BODY_X_SCALE {
                        assert!(
                            d >= ARCH_INNER - 0.001,
                            "wheel well intersects tire at {v:?}"
                        );
                    }
                } else {
                    assert!(d >= ARCH_INNER - 0.001, "arch intersects tire at {v:?}");
                    assert!(
                        v[0].abs() >= ARCH_X_IN * BODY_X_SCALE - 0.001
                            && v[0].abs() <= ARCH_X_OUT * BODY_X_SCALE + 0.001
                    );
                }
            }
        }
    }
    assert!(ARCH_INNER > WHEEL_RADIUS + 0.01);
    assert!(
        ARCH_X_IN * BODY_X_SCALE < WHEEL_CENTER_X && ARCH_X_OUT * BODY_X_SCALE > WHEEL_CENTER_X
    );
}

#[test]
fn shell_panels_share_exact_edges_at_fenders_bumpers_and_doors() {
    for (side, door, front, rear) in [
        (1.0, "door_left", "fender_front_left", "fender_rear_left"),
        (
            -1.0,
            "door_right",
            "fender_front_right",
            "fender_rear_right",
        ),
    ] {
        assert!(shared_at(part(door), part(front), side, 0.38 * BODY_Z_SCALE) >= 3);
        assert!(shared_at(part(door), part(rear), side, -0.38 * BODY_Z_SCALE) >= 3);
        assert!(shared_at(part(front), part("front_bumper"), side, 1.18 * BODY_Z_SCALE) >= 3);
        assert!(shared_at(part(rear), part("rear_bumper"), side, -1.18 * BODY_Z_SCALE) >= 3);
        for (fender, bumper, z) in [(front, "front_bumper", 1.18), (rear, "rear_bumper", -1.18)] {
            for t in [0.0, 0.08, 0.18, 0.28, 0.48, 0.68, 0.84, 1.0] {
                let v = exterior::side_point(side, z, t);
                let v = [
                    v[0] * BODY_X_SCALE,
                    v[1] * BODY_Y_SCALE,
                    v[2] * BODY_Z_SCALE,
                ];
                assert!(
                    has_vertex(part(fender), v),
                    "fender corner missing at {z}, {t}"
                );
                assert!(
                    has_vertex(part(bumper), v),
                    "bumper corner missing at {z}, {t}"
                );
            }
        }
        for (fender, arch, z) in [
            (
                front,
                if side > 0.0 {
                    "arch_front_left"
                } else {
                    "arch_front_right"
                },
                WHEEL_Z,
            ),
            (
                rear,
                if side > 0.0 {
                    "arch_rear_left"
                } else {
                    "arch_rear_right"
                },
                -WHEEL_Z,
            ),
        ] {
            let outer = exterior::arch_half(ARCH_OUTER);
            for i in 0..=ARCH_SEGMENTS {
                let station = z - outer + 2.0 * outer * i as f32 / ARCH_SEGMENTS as f32;
                let v = exterior::side_point(side, station, 1.0);
                let world = [
                    v[0] * BODY_X_SCALE,
                    v[1] * BODY_Y_SCALE,
                    v[2] * BODY_Z_SCALE,
                ];
                assert!(
                    has_vertex(part(fender), world),
                    "shell arch seam at {fender}: {station}"
                );
                assert!(
                    has_vertex(part(arch), world),
                    "arch seam at {arch}: {station}"
                );
            }
        }
    }
}

#[test]
fn underbody_and_rockers_attach_to_chassis_and_shell() {
    let chassis = part("chassis_undertray");
    let [lo, hi] = minmax(chassis);
    assert!(lo[0] < -0.85 * BODY_X_SCALE && lo[0] > -0.88 * BODY_X_SCALE);
    assert!(hi[0] > 0.85 * BODY_X_SCALE && hi[0] < 0.88 * BODY_X_SCALE);
    close(lo[2], -1.28 * BODY_Z_SCALE);
    close(hi[2], 1.28 * BODY_Z_SCALE);
    for (side, name) in [(1.0, "sill_left"), (-1.0, "sill_right")] {
        let sill = part(name);
        let [lo, hi] = minmax(sill);
        close(lo[1], 0.315 * BODY_Y_SCALE);
        close(hi[1], 0.365 * BODY_Y_SCALE);
        for z in [-0.38, 0.0, 0.38] {
            let v = [
                side * 0.74 * BODY_X_SCALE,
                0.315 * BODY_Y_SCALE,
                z * BODY_Z_SCALE,
            ];
            assert!(has_vertex(sill, v));
            assert!(has_vertex(chassis, v));
            let outer = exterior::side_point(side, z, 1.0);
            assert!(has_vertex(
                sill,
                [
                    outer[0] * BODY_X_SCALE,
                    outer[1] * BODY_Y_SCALE,
                    outer[2] * BODY_Z_SCALE
                ]
            ));
        }
    }
    let parts = model()
        .parts
        .iter()
        .filter(|p| {
            matches!(
                p.name,
                "chassis_undertray" | "sill_left" | "sill_right" | "front_bumper" | "rear_bumper"
            )
        })
        .collect::<Vec<_>>();
    for (x, z) in [
        (-0.55, -1.10),
        (-0.55, -0.75),
        (-0.55, -0.40),
        (-0.55, 0.0),
        (-0.55, 0.40),
        (-0.55, 0.75),
        (-0.55, 1.10),
        (0.0, -1.22),
        (0.0, -0.75),
        (0.0, 0.0),
        (0.0, 0.75),
        (0.0, 1.22),
        (0.55, -1.10),
        (0.55, -0.75),
        (0.55, -0.40),
        (0.55, 0.0),
        (0.55, 0.40),
        (0.55, 0.75),
        (0.55, 1.10),
        (-0.70, -0.38),
        (0.70, 0.38),
        (-0.70, -1.22),
        (0.70, 1.22),
        (-0.78, -1.18),
        (0.78, 1.18),
    ] {
        let point = [x * BODY_X_SCALE, z * BODY_Z_SCALE];
        assert!(
            parts
                .iter()
                .any(|p| p.faces.iter().any(|f| f.normal()[1] < -0.1
                    && f.points.iter().all(|v| v[1] <= 0.43 * BODY_Y_SCALE)
                    && (inside_xz(point, f.points[0], f.points[1], f.points[2])
                        || inside_xz(point, f.points[0], f.points[2], f.points[3])))),
            "underbody gap at {x},{z}"
        );
    }
    for f in &chassis.faces {
        for v in f.points {
            if v[0].abs() <= 0.64 * BODY_X_SCALE {
                continue;
            }
            for z in [-WHEEL_CENTER_Z, WHEEL_CENTER_Z] {
                assert!(
                    (v[1] - WHEEL_Y).hypot(v[2] - z) >= WHEEL_RADIUS - 0.001,
                    "undertray intersects tire at {v:?}"
                );
            }
        }
    }
}

#[test]
fn fascia_lights_mirrors_and_axles_are_attached() {
    for (name, direction) in [("front_bumper", 1.0), ("rear_bumper", -1.0)] {
        let p = part(name);
        let [lo, hi] = minmax(p);
        close(lo[0], -0.84 * BODY_X_SCALE);
        close(hi[0], 0.84 * BODY_X_SCALE);
        assert!(has_vertex(
            p,
            [
                -0.84 * BODY_X_SCALE,
                0.32 * BODY_Y_SCALE,
                direction * 1.18 * BODY_Z_SCALE
            ]
        ));
        assert!(has_vertex(
            p,
            [
                0.84 * BODY_X_SCALE,
                0.32 * BODY_Y_SCALE,
                direction * 1.18 * BODY_Z_SCALE
            ]
        ));
        assert!(has_vertex(
            p,
            [
                0.0,
                exterior::top_y(0.0, direction * 1.26) * BODY_Y_SCALE,
                direction * 1.26 * BODY_Z_SCALE
            ]
        ));
        assert!(has_vertex(
            p,
            [
                0.0,
                (exterior::top_y(0.0, direction * 1.28) - 0.025) * BODY_Y_SCALE,
                direction * 1.28 * BODY_Z_SCALE
            ]
        ));
        assert!(p.faces.iter().any(|f| {
            f.material == Material::Bumper
                && f.points
                    .iter()
                    .any(|v| (v[2] - direction * 1.30 * BODY_Z_SCALE).abs() < 0.001)
        }));
        assert!(p.faces.iter().any(|f| {
            f.material == Material::Bumper
                && f.points
                    .iter()
                    .any(|v| (v[2] - direction * 1.24 * BODY_Z_SCALE).abs() < 0.001)
        }));
    }
    for (name, direction) in [
        ("front_light_left", 1.0),
        ("front_light_right", 1.0),
        ("rear_light_left", -1.0),
        ("rear_light_right", -1.0),
    ] {
        let side = if name.ends_with("left") { 1.0 } else { -1.0 };
        let z = exterior::nose_z(side * 0.40, 0.60, direction);
        assert!(
            has_vertex(
                part(name),
                [
                    side * 0.40 * BODY_X_SCALE,
                    0.60 * BODY_Y_SCALE,
                    (z + direction * 0.006) * BODY_Z_SCALE
                ]
            ),
            "light front not attached: {name}"
        );
        assert!(
            has_vertex(
                part(name),
                [
                    side * 0.40 * BODY_X_SCALE,
                    0.60 * BODY_Y_SCALE,
                    (z - direction * 0.029) * BODY_Z_SCALE
                ]
            ),
            "light back not embedded: {name}"
        );
    }
    for (name, side) in [("mirror_left", 1.0), ("mirror_right", -1.0)] {
        let p = part(name);
        assert!(has_vertex(
            p,
            [
                side * 0.69 * BODY_X_SCALE,
                0.91 * BODY_Y_SCALE,
                0.40 * BODY_Z_SCALE
            ]
        ));
        assert!(has_vertex(
            p,
            [
                side * 0.91 * BODY_X_SCALE,
                0.94 * BODY_Y_SCALE,
                0.36 * BODY_Z_SCALE
            ]
        ));
        let mount = [
            side * 0.76 * BODY_X_SCALE,
            exterior::top_y(0.76, 0.40) * BODY_Y_SCALE,
            0.40 * BODY_Z_SCALE,
        ];
        assert!(has_vertex(p, mount), "mirror body mount missing: {name}");
        assert!(
            has_vertex(
                part(if side > 0.0 {
                    "fender_front_left"
                } else {
                    "fender_front_right"
                }),
                mount
            ),
            "mirror mount is not on the fender: {name}"
        );
        assert!(
            part("cabin_open_frame")
                .faces
                .iter()
                .any(|f| f.points.iter().any(|v| length(sub(
                    *v,
                    [
                        side * 0.69 * BODY_X_SCALE,
                        0.91 * BODY_Y_SCALE,
                        0.40 * BODY_Z_SCALE
                    ]
                )) < 0.045))
        );
    }
    for (name, z) in [
        ("axle_front", WHEEL_CENTER_Z),
        ("axle_rear", -WHEEL_CENTER_Z),
    ] {
        for x in [-WHEEL_CENTER_X, WHEEL_CENTER_X] {
            assert!(has_vertex(part(name), [x, WHEEL_Y, z]));
        }
    }
}

#[test]
fn hood_and_rear_are_shaped_and_normals_face_up() {
    for name in ["hood", "rear_deck"] {
        let p = part(name);
        let faces = p
            .faces
            .iter()
            .filter(|f| matches!(f.material, Material::Paint | Material::PaintLight))
            .collect::<Vec<_>>();
        assert!(faces.len() >= 18);
        let top = faces
            .iter()
            .filter(|f| f.points.iter().all(|v| v[2].abs() < 1.15 * BODY_Z_SCALE));
        assert!(top.clone().count() >= 10);
        for f in top {
            assert!(
                f.normal()[1] > 0.8,
                "{name}: {:?} {:?}",
                f.normal(),
                f.points
            );
        }
        let values = faces
            .iter()
            .flat_map(|f| f.points.iter().map(|v| v[1]))
            .collect::<Vec<_>>();
        assert!(
            values.iter().fold(f32::NEG_INFINITY, |a, &v| a.max(v))
                - values.iter().fold(f32::INFINITY, |a, &v| a.min(v))
                > 0.05
        );
    }
}

#[test]
fn interior_seat_and_collision_measurements_are_separate() {
    close(DRIVER_ATTACHMENT_Y - AVATAR_SEAT_OFFSET, 0.15);
    close(
        DRIVER_ATTACHMENT_Y - AVATAR_SEAT_OFFSET + AVATAR_HIP_Y,
        0.8259,
    );
    close(AVATAR_ROOT_Y, 1.5009);
    close(AVATAR_EYE_Y, 1.6134);
    assert!(COLLISION_Y > DRIVER_ATTACHMENT_Y);
    assert!(SEAT_TOP * BODY_Y_SCALE > FLOOR_Y * BODY_Y_SCALE);
    close(SEAT_Z, -0.0864);
    close(STEERING_CENTER[1], 1.1875);
    close(STEERING_CENTER[2], 0.2976);
    let [lo, hi] = minmax(part("seat_driver"));
    assert!(lo[0] > 0.0 && hi[0] < 0.65 * BODY_X_SCALE);
    assert!(lo[2] < SEAT_Z && hi[2] > SEAT_Z);
    let [lo, hi] = minmax(part("seat_passenger"));
    assert!(hi[0] < 0.0 && lo[0] > -0.65 * BODY_X_SCALE);
    assert!(
        part("steering_wheel")
            .faces
            .iter()
            .any(|f| f.points.iter().all(|p| p[0] > 0.15))
    );
    assert!(
        part("pedals_driver")
            .faces
            .iter()
            .all(|f| f.points.iter().all(|p| p[0] > 0.15))
    );
    assert!(
        part("footrest_passenger")
            .faces
            .iter()
            .all(|f| f.points.iter().all(|p| p[0] < -0.15))
    );
}

#[test]
fn cockpit_avatar_palms_and_feet_reach_the_actual_contacts() {
    for slim in [false, true] {
        for i in -28..=28 {
            let steering = i as f32 / 28.0;
            for side in [-1.0, 1.0] {
                let palm = avatar::arm_point(side, steering, slim, avatar::PALM_Y);
                let target = steering_grip(steering, side);
                assert!(
                    palm.into_iter()
                        .zip(target)
                        .all(|(a, b)| (a - b).abs() < 0.0002),
                    "slim={slim} steering={steering} side={side}: {palm:?} != {target:?}"
                );
            }
        }
    }
    for i in -100..=100 {
        let pedal = i as f32 / 100.0;
        for right in [false, true] {
            let foot = avatar::leg_point(true, right, pedal, 12.0, 2.0);
            close_v(foot, avatar::foot(true, right, pedal));
        }
    }
    for right in [false, true] {
        close_v(
            avatar::leg_point(false, right, 0.0, 12.0, 2.0),
            passenger_foot(right),
        );
    }
    assert!(passenger_foot(false)[0] - passenger_foot(true)[0] > 0.22);
}

#[test]
fn brake_and_throttle_are_separate_and_share_their_floor_hinges() {
    for (name, throttle) in [("pedal_brake", false), ("pedal_throttle", true)] {
        let [_, hi] = minmax(part(name));
        assert!(hi[1] > 0.65 && hi[2] > 0.6);
        assert!(part(name).faces.iter().flat_map(|f| f.points).any(|p| {
            (p[0] - pedal_pivot(throttle)[0]).abs() < 0.03
                && (p[1] - pedal_pivot(throttle)[1]).abs() < 0.03
                && (p[2] - pedal_pivot(throttle)[2]).abs() < 0.03
        }));
    }
    assert_eq!(pedal_angle(true, 1.0), PEDAL_ANGLE);
    assert_eq!(pedal_angle(true, -1.0), 0.0);
    assert_eq!(pedal_angle(false, -1.0), PEDAL_ANGLE);
    assert_eq!(pedal_angle(false, 1.0), 0.0);
    assert_eq!(pedal_angle(true, f32::NAN), 0.0);
    let neutral = pedal_contact(true, 0.0);
    let pressed = pedal_contact(true, 1.0);
    assert!(pressed[2] > neutral[2]);
    assert!(pressed[1] < neutral[1]);
    assert_eq!(pedal_contact(false, 1.0), pedal_contact(false, 0.0));
}

#[test]
fn visual_bounds_collision_and_render_culling_are_consistent() {
    let [lo, hi] = model().bounds();
    assert!(lo[0] > -1.38 && hi[0] < 1.38);
    assert!(lo[1] >= -0.001 && lo[1] < 0.01);
    assert!(hi[1] > 1.50 && hi[1] < 1.60);
    assert!(lo[2] > -2.60 && hi[2] < 2.60);
    for i in 0..3 {
        assert!(lo[i] >= RENDER_BOUNDS[0][i]);
        assert!(hi[i] <= RENDER_BOUNDS[1][i]);
    }
    assert!(COLLISION_X >= hi[0] && COLLISION_X >= -lo[0]);
    assert!(COLLISION_Z >= hi[2] && COLLISION_Z >= -lo[2]);
    assert!(COLLISION_Y >= hi[1]);
    assert!(RENDER_BOUNDS[1][0] > COLLISION_X.hypot(COLLISION_Z));
    assert!(RENDER_BOUNDS[1][2] > COLLISION_X.hypot(COLLISION_Z));
    let collision = collision();
    assert!(collision.len() >= 15);
    assert!(
        collision
            .iter()
            .all(|p| p.faces.iter().all(|f| f.material == Material::Collision))
    );
    assert!(
        !collision
            .iter()
            .any(|p| p.name.contains("seat") || p.name.contains("glass"))
    );
}

#[test]
fn textures_are_namespaced_and_lights_are_opaque() {
    let mut sprites = HashSet::new();
    for m in Material::ALL {
        if let Some(s) = m.sprite() {
            assert!(s.starts_with("vehicleuke:gui/car/"));
            sprites.insert(s);
        }
        assert!(m.tint() <= 0xFFFFFF);
    }
    assert_eq!(sprites.len(), 11);
    assert!(Material::Headlight.unlit());
    assert!(Material::Tail.unlit());
    assert!(!Material::Paint.unlit());
    assert!(!Material::Seat.unlit());
}

#[test]
fn shell_station_grid_is_ordered_and_symmetric() {
    let mut stations = HashMap::new();
    for z in exterior::stations() {
        assert!(z >= BODY_REAR && z <= BODY_FRONT);
        stations.insert((z * 100_000.0).round() as i32, z);
    }
    assert!(stations.len() > 60);
    for z in exterior::stations() {
        assert!(
            stations.contains_key(&((-z * 100_000.0).round() as i32)),
            "missing symmetric station {z}"
        );
    }
    for z in exterior::stations() {
        let xs = exterior::top_xs(z);
        assert!(
            xs.windows(2).all(|p| p[0] < p[1]),
            "unordered top stations at {z}: {xs:?}"
        );
    }
}
