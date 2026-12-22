use super::*;
use std::collections::HashSet;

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

#[test]
fn authored_components_are_named_unique_and_finite() {
    let m = model();
    assert!(m.parts.len() >= 45);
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
        "interior_floor",
        "seat_driver",
        "seat_passenger",
        "dashboard",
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
    assert!(frame.faces.iter().all(|f| f.material == Material::Paint
        || f.material == Material::PaintDark
        || f.material == Material::Trim));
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
        ("wheel_front_left", WHEEL_X, WHEEL_Z),
        ("wheel_front_right", -WHEEL_X, WHEEL_Z),
        ("wheel_rear_left", WHEEL_X, -WHEEL_Z),
        ("wheel_rear_right", -WHEEL_X, -WHEEL_Z),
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
    assert!(WHEEL_X - WHEEL_HALF_WIDTH > 0.60);
    assert!(WHEEL_Y - WHEEL_RADIUS < 0.001);
}

#[test]
fn wheel_spin_and_steering_pivots_are_local() {
    for wheel in &model().wheels {
        for face in &wheel.part.faces {
            for p in face.points {
                assert!(p[0].abs() < 0.20);
                assert!(p[1].abs() <= WHEEL_RADIUS + 0.001);
                assert!(p[2].abs() <= WHEEL_RADIUS + 0.001);
            }
        }
    }
    close_v(rotate_x([0.0, 0.3, 0.0], PI / 2.0), [0.0, 0.0, 0.3]);
    close_v(rotate_y([0.0, 0.0, 1.0], PI / 2.0), [1.0, 0.0, 0.0]);
    close_v(rotate_y([0.0, 0.0, 1.0], -PI / 2.0), [-1.0, 0.0, 0.0]);
    for x in [-WHEEL_X, WHEEL_X] {
        for z in [-WHEEL_Z, WHEEL_Z] {
            let center = [x, WHEEL_Y, z];
            let p = add(
                center,
                rotate_y(rotate_x([0.0, 0.3, 0.0], PI / 2.0), PI / 2.0),
            );
            close_v(p, [x + 0.3, WHEEL_Y, z]);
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
        let faces = p
            .faces
            .iter()
            .filter(|f| f.material == Material::Arch)
            .collect::<Vec<_>>();
        assert_eq!(faces.len(), ARCH_SEGMENTS);
        for f in faces {
            for v in f.points {
                close(
                    ((v[1] - WHEEL_Y).powi(2) + (v[2] - z).powi(2)).sqrt(),
                    ARCH_INNER,
                );
                assert!(v[0].abs() >= ARCH_X_IN - 0.001 && v[0].abs() <= ARCH_X_OUT + 0.001);
            }
        }
        assert!(
            p.faces
                .iter()
                .filter(|f| f.material == Material::PaintDark)
                .all(|f| f.points.iter().all(|p| p[0] * side > 0.0))
        );
    }
    assert!(ARCH_INNER > WHEEL_RADIUS + 0.04);
    assert!(ARCH_X_IN < WHEEL_X && ARCH_X_OUT > WHEEL_X);
}

#[test]
fn hood_and_rear_are_shaped_and_normals_face_up() {
    for name in ["hood", "rear_deck"] {
        let p = part(name);
        let faces = p
            .faces
            .iter()
            .filter(|f| f.material == Material::Paint || f.material == Material::PaintLight)
            .collect::<Vec<_>>();
        assert!(faces.len() >= 18);
        let top = faces
            .iter()
            .filter(|f| f.points.iter().all(|v| v[2].abs() < 1.15));
        assert!(top.clone().count() >= 10);
        assert!(top.into_iter().all(|f| f.normal()[1] > 0.8));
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
    close(DRIVER_ATTACHMENT_Y - AVATAR_SEAT_OFFSET, SEAT_TOP);
    assert!(COLLISION_Y > DRIVER_ATTACHMENT_Y);
    assert!(SEAT_TOP > FLOOR_Y);
    let [lo, hi] = minmax(part("seat_driver"));
    assert!(lo[0] > 0.0 && hi[0] < 0.65);
    assert!(lo[2] < SEAT_Z && hi[2] > SEAT_Z);
    let [lo, hi] = minmax(part("seat_passenger"));
    assert!(hi[0] < 0.0 && lo[0] > -0.65);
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
fn visual_bounds_collision_and_render_culling_are_consistent() {
    let [lo, hi] = model().bounds();
    assert!(lo[0] > -1.0 && hi[0] < 1.0);
    assert!(lo[1] >= -0.001 && lo[1] < 0.01);
    assert!(hi[1] > 1.15 && hi[1] < 1.25);
    assert!(lo[2] > -1.30 && hi[2] < 1.30);
    for i in 0..3 {
        assert!(lo[i] >= RENDER_BOUNDS[0][i]);
        assert!(hi[i] <= RENDER_BOUNDS[1][i]);
    }
    assert!(COLLISION_X >= hi[0] && COLLISION_X >= -lo[0]);
    assert!(COLLISION_Z >= hi[2] && COLLISION_Z >= -lo[2]);
    assert!(COLLISION_Y >= hi[1]);
    assert!(RENDER_BOUNDS[1][0] > (COLLISION_X.hypot(COLLISION_Z)));
    assert!(RENDER_BOUNDS[1][2] > (COLLISION_X.hypot(COLLISION_Z)));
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
