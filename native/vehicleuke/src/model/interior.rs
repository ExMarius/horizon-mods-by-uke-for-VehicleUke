use super::*;

pub fn build(parts: &mut Vec<Part>) {
    floor(parts);
    seats(parts);
    dashboard(parts);
    steering(parts);
    console(parts);
    pedals(parts);
    door_panels(parts);
}

fn floor(parts: &mut Vec<Part>) {
    let mut p = Part::new("interior_floor");
    bevel_box(
        &mut p,
        [-0.64, 0.38, -0.48],
        [0.64, FLOOR_Y, 0.43],
        0.06,
        Material::Carpet,
    );
    // Rear bulkhead is below the open rear opening; it is not rear glass.
    box_at(
        &mut p,
        [-0.62, 0.42, -0.53],
        [0.62, 0.69, -0.48],
        Material::Dashboard,
    );
    for x in [-0.34, 0.34] {
        bevel_box(
            &mut p,
            [x - 0.23, 0.42, 0.08],
            [x + 0.23, 0.435, 0.39],
            0.025,
            Material::Carpet,
        );
    }
    parts.push(p);
}

fn seats(parts: &mut Vec<Part>) {
    for (name, side) in [("seat_driver", 1.0), ("seat_passenger", -1.0)] {
        let mut p = Part::new(name);
        let x = side * SEAT_X_AUTHORED;
        for rail in [-0.15, 0.15] {
            box_at(
                &mut p,
                [x + rail - 0.018, 0.42, -0.25],
                [x + rail + 0.018, 0.53, 0.0],
                Material::MetalDark,
            );
        }
        bevel_box(
            &mut p,
            [x - 0.23, 0.53, -0.30],
            [x + 0.23, 0.60, 0.04],
            0.045,
            Material::SeatBase,
        );
        bevel_box(
            &mut p,
            [x - 0.205, 0.60, -0.265],
            [x + 0.205, SEAT_TOP, 0.015],
            0.045,
            Material::Seat,
        );
        for edge in [-1.0, 1.0] {
            bevel_box(
                &mut p,
                [x + edge * 0.17 - 0.035, 0.62, -0.24],
                [x + edge * 0.17 + 0.035, 0.70, 0.0],
                0.018,
                Material::SeatBolster,
            );
        }
        // Backrest: a genuine tapered, reclined shell, not a vertical cuboid.
        let sections = [
            (SEAT_TOP, -0.30, 0.22, 0.09),
            (0.76, -0.33, 0.215, 0.10),
            (0.91, -0.37, 0.20, 0.09),
            (1.00, -0.40, 0.17, 0.075),
        ];
        let rings: Vec<[V; 8]> = sections
            .iter()
            .map(|&(y, z, w, t)| footprint([x - w, y, z - t * 0.5], [x + w, y, z + t * 0.5], 0.035))
            .collect();
        for j in 0..rings.len() - 1 {
            for i in 0..8 {
                let k = (i + 1) % 8;
                let a = rings[j][i];
                let b = rings[j + 1][i];
                let c = rings[j + 1][k];
                let d = rings[j][k];
                let material = if i == 0 || i == 7 || i == 1 {
                    Material::SeatBase
                } else {
                    Material::Seat
                };
                p.face([a, b, c, d], material);
            }
        }
        fan(&mut p, [x, 1.00, -0.40], &rings[3], Material::Seat, true);
        fan(
            &mut p,
            [x, SEAT_TOP, -0.30],
            &rings[0],
            Material::SeatBase,
            false,
        );
        for edge in [-1.0, 1.0] {
            beam(
                &mut p,
                [x + edge * 0.17, 0.70, -0.245],
                [x + edge * 0.15, 0.93, -0.325],
                0.026,
                Material::SeatBolster,
            );
        }
        for rail in [-0.075, 0.075] {
            cylinder(
                &mut p,
                [x + rail, 0.98, -0.40],
                [x + rail, 1.045, -0.405],
                0.012,
                8,
                Material::MetalDark,
            );
        }
        bevel_box(
            &mut p,
            [x - 0.13, 1.035, -0.46],
            [x + 0.13, 1.15, -0.34],
            0.035,
            Material::Seat,
        );
        // Stitching is physical raised geometry and is deliberately separate from the cushion.
        for edge in [-1.0, 1.0] {
            beam(
                &mut p,
                [x + edge * 0.13, SEAT_TOP + 0.004, -0.20],
                [x + edge * 0.13, SEAT_TOP + 0.004, -0.02],
                0.004,
                Material::SeatBolster,
            );
        }
        // Keep the physical cushion and backrest centred on the rider attachment.
        let shift = SEAT_Z_AUTHORED + 0.13;
        for face in &mut p.faces {
            for point in &mut face.points {
                point[2] += shift;
            }
        }
        parts.push(p);
    }
}

fn dashboard(parts: &mut Vec<Part>) {
    let mut p = Part::new("dashboard");
    let xs = [-0.65, -0.54, -0.30, 0.0, 0.30, 0.54, 0.65];
    let top = [0.78, 0.84, 0.88, 0.84, 0.88, 0.84, 0.78];
    for j in 0..xs.len() - 1 {
        let a = [xs[j], 0.68, 0.42];
        let b = [xs[j + 1], 0.68, 0.42];
        let c = [xs[j + 1], top[j + 1], 0.45];
        let d = [xs[j], top[j], 0.45];
        p.face([d, c, b, a], Material::Dashboard);
        let e = [xs[j], top[j], 0.58];
        let f = [xs[j + 1], top[j + 1], 0.58];
        p.face([e, f, c, d], Material::Dashboard);
        let g = [xs[j], 0.68, 0.58];
        let h = [xs[j + 1], 0.68, 0.58];
        p.face([g, h, f, e], Material::Dashboard);
    }
    for (x, y) in [(-0.65, 0.78), (0.65, 0.78)] {
        let a = [x, 0.68, 0.42];
        let b = [x, y, 0.45];
        let c = [x, y, 0.58];
        let d = [x, 0.68, 0.58];
        if x < 0.0 {
            p.face([d, c, b, a], Material::Dashboard);
        } else {
            p.face([a, b, c, d], Material::Dashboard);
        }
    }
    // The passenger-side glovebox is a separate framed panel and handle.
    box_at(
        &mut p,
        [-0.50, 0.70, 0.407],
        [-0.18, 0.77, 0.423],
        Material::Console,
    );
    box_at(
        &mut p,
        [-0.37, 0.725, 0.395],
        [-0.28, 0.742, 0.408],
        Material::MetalDark,
    );
    parts.push(p);
    for (name, x, y, r, mat) in [
        ("speedometer", 0.34, 0.81, 0.103, Material::GaugeSpeed),
        ("tachometer", 0.17, 0.80, 0.085, Material::GaugeTach),
        ("fuel_gauge", 0.49, 0.80, 0.070, Material::GaugeFuel),
    ] {
        let mut g = Part::new(name);
        ring(
            &mut g,
            [x, y, 0.408],
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            r * 0.84,
            r,
            0.014,
            20,
            Material::MetalDark,
        );
        disk(
            &mut g,
            [x, y, 0.398],
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            r * 0.84,
            24,
            Material::GaugeFace,
        );
        // The printed face is on a physical dial; ticks and needle remain separate 3D geometry.
        plane(
            &mut g,
            [x, y, 0.394],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            r * 1.68,
            r * 1.68,
            mat,
        );
        for j in 0..12 {
            let a = PI * 0.12 + PI * 1.76 * j as f32 / 11.0;
            let p1 = [x + (r * 0.72) * a.cos(), y + (r * 0.72) * a.sin(), 0.389];
            let p2 = [x + (r * 0.80) * a.cos(), y + (r * 0.80) * a.sin(), 0.389];
            beam(&mut g, p1, p2, 0.0028, Material::Metal);
        }
        let a: f32 = if mat == Material::GaugeSpeed {
            0.75
        } else if mat == Material::GaugeTach {
            1.55
        } else {
            2.25
        };
        beam(
            &mut g,
            [x, y, 0.382],
            [x + r * 0.58 * a.cos(), y + r * 0.58 * a.sin(), 0.382],
            0.004,
            Material::GaugeNeedle,
        );
        cylinder(
            &mut g,
            [x, y, 0.375],
            [x, y, 0.387],
            0.012,
            12,
            Material::MetalDark,
        );
        parts.push(g);
    }
    let mut controls = Part::new("dashboard_controls");
    for (i, mat) in [
        Material::WarningRed,
        Material::WarningAmber,
        Material::WarningGreen,
    ]
    .iter()
    .enumerate()
    {
        let x = 0.20 + i as f32 * 0.11;
        box_at(
            &mut controls,
            [x - 0.012, 0.705, 0.389],
            [x + 0.012, 0.720, 0.405],
            *mat,
        );
    }
    for i in 0..4 {
        let x = -0.10 + i as f32 * 0.060;
        cylinder(
            &mut controls,
            [x, 0.735, 0.405],
            [x, 0.735, 0.385],
            0.013,
            10,
            Material::MetalDark,
        );
        cylinder(
            &mut controls,
            [x, 0.735, 0.382],
            [x, 0.735, 0.378],
            0.007,
            10,
            Material::Metal,
        );
    }
    parts.push(controls);
    for (name, x) in [
        ("vent_left", 0.58),
        ("vent_right", -0.53),
        ("vent_center", -0.08),
    ] {
        let mut v = Part::new(name);
        box_at(
            &mut v,
            [x - 0.065, 0.78, 0.405],
            [x + 0.065, 0.84, 0.425],
            Material::Trim,
        );
        for j in 0..4 {
            let y = 0.79 + j as f32 * 0.012;
            box_at(
                &mut v,
                [x - 0.055, y - 0.002, 0.395],
                [x + 0.055, y + 0.002, 0.408],
                Material::MetalDark,
            );
        }
        for j in 0..3 {
            let xx = x - 0.04 + j as f32 * 0.04;
            box_at(
                &mut v,
                [xx - 0.002, 0.785, 0.392],
                [xx + 0.002, 0.835, 0.402],
                Material::MetalDark,
            );
        }
        parts.push(v);
    }
    // The upper edge must stay behind the sloping windshield frame. Keep every gauge,
    // control and vent attached to the dashboard when moving the assembly together.
    let start = parts
        .iter()
        .position(|part| part.name == "dashboard")
        .unwrap();
    for part in &mut parts[start..] {
        for face in &mut part.faces {
            for point in &mut face.points {
                point[2] += DASHBOARD_SHIFT;
            }
        }
    }
}

fn steering(parts: &mut Vec<Part>) {
    let mut column = Part::new("steering_column");
    let mut p = Part::new("steering_wheel");
    let c = [
        STEERING_X_AUTHORED,
        STEERING_Y_AUTHORED,
        STEERING_Z_AUTHORED,
    ];
    let axis = normalize([0.0, 0.28, 1.0]);
    cylinder(
        &mut column,
        add(c, scale(axis, 0.025)),
        add(c, scale(axis, 0.20)),
        0.035,
        12,
        Material::MetalDark,
    );
    parts.push(column);
    let u = [1.0, 0.0, 0.0];
    ring(
        &mut p,
        c,
        axis,
        u,
        STEERING_GRIP_RADIUS / BODY_X_SCALE - 0.015,
        STEERING_GRIP_RADIUS / BODY_X_SCALE + 0.015,
        0.028,
        32,
        Material::Steering,
    );
    for a in [PI * 0.5, PI * 7.0 / 6.0, PI * 11.0 / 6.0] {
        let d = [a.cos(), a.sin(), -0.28 * a.sin()];
        let a = add(c, scale(d, 0.045));
        let b = add(c, scale(d, 0.128));
        cylinder(&mut p, a, b, 0.012, 8, Material::Metal);
    }
    cylinder(
        &mut p,
        add(c, scale(axis, -0.025)),
        add(c, scale(axis, 0.025)),
        0.052,
        20,
        Material::MetalDark,
    );
    cylinder(
        &mut p,
        add(c, scale(axis, -0.032)),
        add(c, scale(axis, -0.027)),
        0.027,
        16,
        Material::Paint,
    );
    parts.push(p);
}

fn console(parts: &mut Vec<Part>) {
    let mut p = Part::new("center_console");
    bevel_box(
        &mut p,
        [-0.105, 0.42, -0.25],
        [0.105, 0.62, 0.34],
        0.035,
        Material::Console,
    );
    box_at(
        &mut p,
        [-0.09, 0.62, -0.24],
        [0.09, 0.65, -0.08],
        Material::Trim,
    );
    // A real open storage well: walls and floor, not a solid decorative block.
    box_at(
        &mut p,
        [-0.075, 0.62, -0.22],
        [0.075, 0.635, -0.10],
        Material::SeatBase,
    );
    for x in [-0.08, 0.08] {
        box_at(
            &mut p,
            [x - 0.008, 0.63, -0.23],
            [x + 0.008, 0.67, -0.09],
            Material::MetalDark,
        );
    }
    for z in [-0.23, -0.09] {
        box_at(
            &mut p,
            [-0.08, 0.63, z - 0.008],
            [0.08, 0.67, z + 0.008],
            Material::MetalDark,
        );
    }
    for x in [-0.05, 0.05] {
        ring(
            &mut p,
            [x, 0.64, 0.22],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            0.030,
            0.045,
            0.012,
            16,
            Material::MetalDark,
        );
        cylinder(
            &mut p,
            [x, 0.628, 0.22],
            [x, 0.632, 0.22],
            0.030,
            16,
            Material::Trim,
        );
    }
    parts.push(p);
    let mut g = Part::new("gear_shifter");
    box_at(
        &mut g,
        [-0.055, 0.62, 0.04],
        [0.055, 0.64, 0.15],
        Material::Trim,
    );
    for z in [0.06, 0.13] {
        box_at(
            &mut g,
            [-0.045, 0.641, z - 0.005],
            [0.045, 0.647, z + 0.005],
            Material::MetalDark,
        );
    }
    beam(
        &mut g,
        [0.0, 0.64, 0.09],
        [0.0, 0.75, 0.06],
        0.014,
        Material::MetalDark,
    );
    bevel_box(
        &mut g,
        [-0.027, 0.74, 0.025],
        [0.027, 0.79, 0.085],
        0.012,
        Material::Steering,
    );
    box_at(
        &mut g,
        [-0.012, 0.79, 0.035],
        [0.012, 0.794, 0.055],
        Material::Metal,
    );
    parts.push(g);
    let mut h = Part::new("handbrake");
    beam(
        &mut h,
        [-0.055, 0.63, -0.02],
        [-0.055, 0.72, -0.08],
        0.012,
        Material::MetalDark,
    );
    cylinder(
        &mut h,
        [-0.055, 0.71, -0.08],
        [-0.055, 0.75, -0.10],
        0.018,
        10,
        Material::Steering,
    );
    parts.push(h);
}

fn pedals(parts: &mut Vec<Part>) {
    for (name, x, y) in [
        ("pedals_driver", PEDAL_CLUTCH_X_AUTHORED, 0.49),
        ("pedal_brake", PEDAL_BRAKE_X_AUTHORED, 0.50),
        ("pedal_throttle", PEDAL_THROTTLE_X_AUTHORED, 0.49),
    ] {
        let mut p = Part::new(name);
        beam(
            &mut p,
            [x, PEDAL_PIVOT_Y_AUTHORED, PEDAL_PIVOT_Z_AUTHORED],
            [x, y, 0.37],
            0.010,
            Material::MetalDark,
        );
        let a = [x - 0.028, y, 0.35];
        let b = [x + 0.028, y, 0.35];
        let c = [x + 0.028, y + 0.085, 0.38];
        let d = [x - 0.028, y + 0.085, 0.38];
        p.face([d, c, b, a], Material::MetalDark);
        for j in 0..3 {
            let yy = y + 0.015 + j as f32 * 0.023;
            box_at(
                &mut p,
                [x - 0.023, yy, 0.335],
                [x + 0.023, yy + 0.006, 0.348],
                Material::Metal,
            );
        }
        parts.push(p);
    }
    let mut f = Part::new("footrest_passenger");
    box_at(
        &mut f,
        [-0.43, 0.43, 0.25],
        [-0.25, 0.45, 0.35],
        Material::MetalDark,
    );
    for j in 0..4 {
        let z = 0.26 + j as f32 * 0.022;
        box_at(
            &mut f,
            [-0.42, 0.45, z - 0.003],
            [-0.26, 0.457, z + 0.003],
            Material::Metal,
        );
    }
    parts.push(f);
}

fn door_panels(parts: &mut Vec<Part>) {
    for (name, side) in [
        ("door_interior_left", 1.0_f32),
        ("door_interior_right", -1.0),
    ] {
        let mut p = Part::new(name);
        box_at(
            &mut p,
            [side.min(0.0) * 0.705 + side.max(0.0) * 0.68, 0.46, -0.36],
            [side.max(0.0) * 0.705 + side.min(0.0) * 0.68, 0.72, 0.36],
            Material::Dashboard,
        );
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.705 + side.max(0.0) * 0.65, 0.68, -0.18],
            [side.max(0.0) * 0.705 + side.min(0.0) * 0.65, 0.75, 0.20],
            0.025,
            Material::SeatBolster,
        );
        ring(
            &mut p,
            [side * 0.69, 0.60, -0.23],
            [side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.045,
            0.065,
            0.012,
            16,
            Material::Trim,
        );
        parts.push(p);
    }
}
