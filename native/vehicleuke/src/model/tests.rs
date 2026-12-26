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
fn rotate_about(point: V, pivot: V, axis: V, degrees: f32) -> V {
    let axis = normalize(axis);
    let relative = sub(point, pivot);
    let (sin, cos) = degrees.to_radians().sin_cos();
    add(
        pivot,
        add(
            add(scale(relative, cos), scale(cross(axis, relative), sin)),
            scale(axis, dot(axis, relative) * (1.0 - cos)),
        ),
    )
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
        for p in f.points {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
    }
    [lo, hi]
}

#[test]
fn rotated_collision_extents_match_spawn_and_native_bounds() {
    assert_eq!(collision_extents(0.0), [COLLISION_X, COLLISION_Z]);
    assert_eq!(collision_extents(f32::NAN), [COLLISION_X, COLLISION_Z]);
    let swapped = collision_extents(90.0);
    close(swapped[0], COLLISION_Z);
    close(swapped[1], COLLISION_X);
    assert_eq!(collision_extents(45.0), collision_extents(-45.0));
    assert!(collision_extents(45.0).into_iter().all(|v| v > COLLISION_Z));
}

#[test]
fn reference_components_are_named_unique_and_finite() {
    let m = model();
    assert_eq!(m.parts.len(), 42);
    assert_eq!(m.wheels.len(), 4);
    assert!(m.face_count() > 10_000 && m.face_count() <= 14_000);
    let mut names = HashSet::new();
    for p in m.parts.iter().chain(m.wheels.iter().map(|w| &w.part)) {
        assert!(names.insert(p.name), "duplicate {}", p.name);
        assert!(!p.faces.is_empty(), "{}", p.name);
        for face in &p.faces {
            assert!(face.points.into_iter().flatten().all(f32::is_finite));
            assert!(face.area() > 1e-9);
            assert!(length(face.normal()) > 0.99);
            assert!(matches!(face.material, Material::Reference(_)));
            let r = face.reference.unwrap();
            assert_eq!(r.uv.len(), 3);
            for i in 0..3 {
                assert!(r.uv(i).into_iter().all(|v| (0.0..=1.0).contains(&v)));
                assert!(length(r.normal(i)) > 0.95);
            }
        }
    }
    for name in [
        "body_shell",
        "hood",
        "rear_deck",
        "front_bumper",
        "rear_bumper",
        "front_light_left",
        "rear_light_right",
        "cabin_frame",
        "windshield",
        "side_glass_left",
        "rear_glass",
        "engine",
        "interior_floor",
        "seat_driver",
        "seat_passenger",
        "dashboard",
        "instrument_cluster",
        "cockpit_display",
        "steering_column",
        "steering_wheel",
        "center_console",
        "pedal_brake",
        "pedal_throttle",
        "pedal_clutch",
        "door_interior_left",
        "door_interior_right",
        "roof_interior",
        "front_plate",
        "rear_plate",
    ] {
        assert!(!part(name).faces.is_empty(), "{name}");
    }
}

#[test]
fn cabin_has_authored_glass_and_roof() {
    let mut glass = 0;
    for name in [
        "windshield",
        "side_glass_left",
        "side_glass_right",
        "rear_glass",
    ] {
        let p = part(name);
        assert!(!p.faces.is_empty());
        for f in &p.faces {
            if f.material.translucent() {
                glass += 1;
            }
        }
    }
    assert!(glass > 0);
    assert!(part("roof_interior").double_sided);
    assert!(part("dashboard").double_sided);
    assert!(!part("body_shell").double_sided);
    let [lo, hi] = minmax(part("roof_interior"));
    assert!(lo[1] > 1.0 && hi[1] > 1.20);
    assert!(lo[0] < -0.6 && hi[0] > 0.6);
}

#[test]
fn wheel_centers_radius_and_symmetric_local_geometry() {
    let m = model();
    for (w, (name, x, y, z, radius)) in m.wheels.iter().zip([
        (
            "wheel_front_left",
            WHEEL_X,
            WHEEL_Y,
            WHEEL_FRONT_Z,
            WHEEL_RADIUS,
        ),
        (
            "wheel_front_right",
            -WHEEL_X,
            WHEEL_Y,
            WHEEL_FRONT_Z,
            WHEEL_RADIUS,
        ),
        (
            "wheel_rear_left",
            WHEEL_X,
            WHEEL_REAR_Y,
            WHEEL_REAR_Z,
            WHEEL_REAR_RADIUS,
        ),
        (
            "wheel_rear_right",
            -WHEEL_X,
            WHEEL_REAR_Y,
            WHEEL_REAR_Z,
            WHEEL_REAR_RADIUS,
        ),
    ]) {
        assert_eq!(w.name, name);
        assert_eq!(w.part.name, name);
        close_v(w.center, [x, y, z]);
        let [lo, hi] = minmax(&w.part);
        assert!((lo[1] + radius).abs() < 0.01);
        assert!((hi[1] - radius).abs() < 0.01);
        assert!(lo[2] < -radius + 0.02 && hi[2] > radius - 0.02);
        assert!(lo[0] < -0.13 && hi[0] > 0.13);
        for f in &w.part.faces {
            for p in f.points {
                assert!(p[0].abs() <= WHEEL_HALF_WIDTH + 0.001);
                assert!(p[1].hypot(p[2]) <= radius + 0.01);
            }
        }
    }
    assert!(
        (m.wheels[2].part.faces.len() as i32 - m.wheels[3].part.faces.len() as i32).abs() < 100
    );
    assert!(
        (m.wheels[0].part.faces.len() as i32 - m.wheels[1].part.faces.len() as i32).abs() < 100
    );
    assert!(WHEEL_Y - WHEEL_RADIUS < 0.03);
    assert!(WHEEL_REAR_Y - WHEEL_REAR_RADIUS < 0.001);
    assert_eq!(WHEEL_SCALE, 1.0);
}

#[test]
fn wheel_spin_and_steering_pivots_are_local() {
    close_v(rotate_x([0.0, 0.3, 0.0], PI / 2.0), [0.0, 0.0, 0.3]);
    close_v(rotate_y([0.0, 0.0, 1.0], PI / 2.0), [1.0, 0.0, 0.0]);
    close_v(rotate_y([0.0, 0.0, 1.0], -PI / 2.0), [-1.0, 0.0, 0.0]);
    for w in &model().wheels {
        let p = add(
            w.center,
            rotate_y(rotate_x([0.0, 0.3, 0.0], PI / 2.0), PI / 2.0),
        );
        close_v(p, [w.center[0] + 0.3, w.center[1], w.center[2]]);
    }
}

#[test]
fn fascia_lights_mirrors_and_plates_are_attached() {
    for (name, front) in [
        ("front_light_left", true),
        ("front_light_right", true),
        ("rear_light_left", false),
        ("rear_light_right", false),
        ("front_plate", true),
        ("rear_plate", false),
    ] {
        let [lo, hi] = minmax(part(name));
        if front {
            assert!(lo[2] > 1.0);
        } else {
            assert!(hi[2] < -1.0);
        }
    }
    for (name, side) in [("mirror_left", 1.0), ("mirror_right", -1.0)] {
        let [lo, hi] = minmax(part(name));
        assert!(if side > 0.0 {
            lo[0] > 1.0
        } else {
            hi[0] < -1.0
        });
        assert!(lo[1] > 0.8 && hi[1] < 1.0);
    }
    for name in ["hood", "rear_deck"] {
        let [lo, hi] = minmax(part(name));
        assert!(hi[1] - lo[1] > 0.10);
        assert!(lo[0] < -0.7 && hi[0] > 0.7);
    }
}

#[test]
fn interior_seat_and_collision_measurements_are_separate() {
    close(DRIVER_ATTACHMENT_Y - AVATAR_SEAT_OFFSET, 0.15);
    close(AVATAR_HIP_Y, SEAT_TOP);
    close(AVATAR_ROOT_Y, 0.87);
    close(AVATAR_EYE_Y, 1.0430625);
    assert!(COLLISION_Y > DRIVER_ATTACHMENT_Y);
    assert!(SEAT_TOP > FLOOR_Y);
    close(SEAT_X, 0.44);
    close(SEAT_Z, 0.15);
    close(DRIVER_SEAT_Z, 0.0);
    close(PASSENGER_SEAT_Z, 0.10);
    close(AVATAR_LEG_SCALE, 1.25);
    close(STEERING_CENTER[1], 0.80);
    close(STEERING_CENTER[2], 0.37);
    for name in ["seat_driver", "seat_passenger"] {
        let [lo, hi] = minmax(part(name));
        assert!(lo[2] < SEAT_Z && hi[2] > SEAT_Z);
        assert!(lo[0] < 0.0 && hi[0] > 0.0);
    }
    let [lo, hi] = minmax(part("steering_wheel"));
    assert!(lo[0] > 0.20 && hi[0] < 0.65);
    assert!(lo[1] < 0.65 && hi[1] > 0.95);
    assert_eq!(
        part("steering_wheel")
            .faces
            .iter()
            .filter(|f| f.material == Material::Reference(21))
            .count(),
        754
    );
    assert_eq!(
        part("steering_wheel")
            .faces
            .iter()
            .filter(|f| f.material == Material::Reference(38))
            .count(),
        181
    );
    assert!(part("steering_wheel").faces.iter().any(|f| {
        f.material == Material::Reference(21) && f.points.iter().any(|p| p[1] > 0.95)
    }));
    assert!(!part("steering_column").faces.iter().any(|f| {
        f.material == Material::Reference(21) || f.material == Material::Reference(38)
    }));
    for name in ["pedal_brake", "pedal_throttle", "pedal_clutch"] {
        let [lo, _] = minmax(part(name));
        assert!(lo[0] > 0.15);
    }
    let [_, hi] = minmax(part("footrest_passenger"));
    assert!(hi[0] < -0.15);
}

#[test]
fn imported_steering_wheel_turns_in_the_driver_direction() {
    let top = part("steering_wheel")
        .faces
        .iter()
        .flat_map(|face| face.points)
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .unwrap();
    let left = rotate_about(
        top,
        STEERING_CENTER,
        STEERING_AXIS,
        steering_wheel_angle(1.0),
    );
    let right = rotate_about(
        top,
        STEERING_CENTER,
        STEERING_AXIS,
        steering_wheel_angle(-1.0),
    );
    assert!(
        left[0] > top[0] + 0.01,
        "left rim moved backwards: {top:?} -> {left:?}"
    );
    assert!(
        right[0] < top[0] - 0.01,
        "right rim moved forwards: {top:?} -> {right:?}"
    );
    assert!(steering_wheel_angle(1.0) < 0.0);
}

#[test]
fn cockpit_avatar_palms_and_feet_reach_the_actual_contacts() {
    for slim in [false, true] {
        for i in -28..=28 {
            let steering = i as f32 / 28.0;
            for side in [-1.0, 1.0] {
                let palm = arm_ik::arm_point(side, steering, slim, avatar::PALM_Y);
                let target = steering_grip(steering, side);
                assert!(
                    palm.into_iter()
                        .zip(target)
                        .all(|(a, b)| (a - b).abs() < 0.0002),
                    "{palm:?} != {target:?}"
                );
            }
        }
    }
    for i in -100..=100 {
        let pedal = i as f32 / 100.0;
        for right in [false, true] {
            close_v(
                avatar::leg_point(true, right, pedal, 12.0, 2.0),
                avatar::foot(true, right, pedal),
            );
        }
    }
    for right in [false, true] {
        close_v(
            avatar::leg_point(false, right, 0.0, 12.0, 2.0),
            passenger_foot(right),
        );
    }
    assert!(passenger_foot(false)[0] - passenger_foot(true)[0] > 0.18);
}

#[test]
fn brake_and_throttle_are_separate_and_share_their_floor_hinges() {
    for (name, throttle) in [("pedal_brake", false), ("pedal_throttle", true)] {
        let [lo, hi] = minmax(part(name));
        assert!(hi[1] > 0.40 && hi[2] > 0.90);
        assert!(lo[0] > 0.15);
        assert!(part(name).faces.iter().flat_map(|f| f.points).any(|p| {
            (p[0] - pedal_pivot(throttle)[0]).abs() < 0.10
                && (p[1] - pedal_pivot(throttle)[1]).abs() < 0.13
                && (p[2] - pedal_pivot(throttle)[2]).abs() < 0.13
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
    let [lo, hi] = minmax(part("pedal_clutch"));
    assert!(lo[0] > 0.50 && hi[0] < 0.65);
}

#[test]
fn visual_bounds_collision_and_render_culling_are_consistent() {
    let [lo, hi] = model().bounds();
    assert!(lo[0] > -1.38 && hi[0] < 1.38);
    assert!(lo[1] >= -0.001 && lo[1] < 0.01);
    assert!(hi[1] > 1.25 && hi[1] < 1.35);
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
fn catalog_meshes_fit_conservative_spawn_and_render_bounds() {
    for car in catalog::CARS.iter().skip(1) {
        let [lo, hi] = car.model().bounds();
        assert!(
            lo[0] >= -COLLISION_X && hi[0] <= COLLISION_X,
            "{} exceeds collision width: {lo:?}..{hi:?}",
            car.slug
        );
        assert!(
            lo[2] >= -COLLISION_Z && hi[2] <= COLLISION_Z,
            "{} exceeds collision length: {lo:?}..{hi:?}",
            car.slug
        );
        assert!(
            hi[1] <= COLLISION_Y,
            "{} exceeds collision height: {lo:?}..{hi:?}",
            car.slug
        );
        for axis in 0..3 {
            assert!(
                lo[axis] >= RENDER_BOUNDS[0][axis] && hi[axis] <= RENDER_BOUNDS[1][axis],
                "{} exceeds render bounds on axis {axis}: {lo:?}..{hi:?}",
                car.slug
            );
        }
    }
}

#[test]
fn reference_atlas_and_transparency_are_valid() {
    assert_eq!(reference::MATERIAL_COUNT, 77);
    assert_eq!(reference::ATLAS.len(), 512 * 512 * 4);
    for index in 0..reference::MATERIAL_COUNT as u8 {
        let m = Material::Reference(index);
        assert!(m.tint() <= 0xFFFFFF);
        assert!(m.fallback() <= 0xFFFFFF);
        assert!((0.0..=1.0).contains(&m.alpha()));
        assert!(m.name().starts_with("ref_"));
    }
    assert!(Material::Reference(3).translucent());
    assert!(Material::Reference(36).cutout());
    assert!(Material::Reference(37).cutout());
    assert!(Material::Reference(38).cutout());
    assert!(Material::Reference(40).cutout());
    assert!(Material::Reference(54).cutout());
    assert!(Material::Reference(3).alpha() < 0.25);
    assert_eq!(Material::Reference(36).alpha(), 1.0);
    let mut sprites = HashSet::new();
    for m in Material::ALL {
        if let Some(s) = m.sprite() {
            assert!(s.starts_with("vehicleuke:gui/car/"));
            sprites.insert(s);
        }
    }
    assert_eq!(sprites.len(), 11);
}
