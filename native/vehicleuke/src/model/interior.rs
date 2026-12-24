use super::{
    surface::{quad, tube},
    *,
};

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
        for edge in [-1.0, 1.0] {
            beam(
                &mut p,
                [x + edge * 0.20, 0.437, 0.10],
                [x + edge * 0.20, 0.437, 0.35],
                0.003,
                Material::Accent,
            );
        }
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
            (SEAT_TOP, -0.23, 0.22, 0.09),
            (0.76, -0.25, 0.215, 0.10),
            (0.91, -0.28, 0.20, 0.09),
            (1.00, -0.31, 0.17, 0.075),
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
        fan(&mut p, [x, 1.00, -0.31], &rings[3], Material::Seat, true);
        fan(
            &mut p,
            [x, SEAT_TOP, -0.23],
            &rings[0],
            Material::SeatBase,
            false,
        );
        for edge in [-1.0, 1.0] {
            beam(
                &mut p,
                [x + edge * 0.17, 0.70, -0.205],
                [x + edge * 0.15, 0.93, -0.245],
                0.026,
                Material::SeatBolster,
            );
            beam(
                &mut p,
                [x + edge * 0.145, 0.72, -0.170],
                [x + edge * 0.13, 0.92, -0.205],
                0.004,
                Material::Accent,
            );
            ring(
                &mut p,
                [x + edge * 0.075, 0.865, -0.197],
                [0.0, 0.0, -1.0],
                [1.0, 0.0, 0.0],
                0.017,
                0.025,
                0.006,
                10,
                Material::MetalDark,
            );
            disk(
                &mut p,
                [x + edge * 0.075, 0.865, -0.201],
                [0.0, 0.0, -1.0],
                [1.0, 0.0, 0.0],
                0.016,
                10,
                Material::Trim,
            );
        }
        for rail in [-0.075, 0.075] {
            cylinder(
                &mut p,
                [x + rail, 0.98, -0.31],
                [x + rail, 1.085, -0.32],
                0.012,
                8,
                Material::MetalDark,
            );
        }
        bevel_box(
            &mut p,
            [x - 0.13, 1.075, -0.38],
            [x + 0.13, 1.22, -0.26],
            0.035,
            Material::Seat,
        );
        box_at(
            &mut p,
            [x - 0.012, 1.125, -0.252],
            [x + 0.012, 1.175, -0.247],
            Material::Accent,
        );
        // Stitching is physical raised geometry and is deliberately separate from the cushion.
        for edge in [-1.0, 1.0] {
            beam(
                &mut p,
                [x + edge * 0.13, SEAT_TOP + 0.004, -0.20],
                [x + edge * 0.13, SEAT_TOP + 0.004, -0.02],
                0.004,
                Material::Accent,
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
    let mut cluster = Part::new("instrument_cluster");
    bevel_box(
        &mut cluster,
        [0.095, 0.87, 0.51],
        [0.60, 1.10, 0.55],
        0.035,
        Material::Trim,
    );
    bevel_box(
        &mut cluster,
        [0.115, 0.89, 0.49],
        [0.58, 1.08, 0.515],
        0.025,
        Material::Dashboard,
    );
    for (x, y) in [(0.115, 0.90), (0.58, 0.90), (0.115, 1.07), (0.58, 1.07)] {
        cylinder(
            &mut cluster,
            [x, y, 0.475],
            [x, y, 0.493],
            0.009,
            8,
            Material::MetalDark,
        );
    }
    beam(
        &mut cluster,
        [0.13, 1.085, 0.49],
        [0.56, 1.085, 0.49],
        0.004,
        Material::Accent,
    );
    parts.push(cluster);
    for (name, x, y, r, mat) in [
        ("speedometer", 0.34, 1.02, 0.095, Material::GaugeSpeed),
        ("tachometer", 0.17, 1.00, 0.075, Material::GaugeTach),
        ("fuel_gauge", 0.50, 1.00, 0.065, Material::GaugeFuel),
    ] {
        let mut g = Part::new(name);
        ring(
            &mut g,
            [x, y, 0.488],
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
            [x, y, 0.478],
            [0.0, 0.0, -1.0],
            [-1.0, 0.0, 0.0],
            r * 0.84,
            24,
            Material::GaugeFace,
        );
        // The printed face is on a physical dial; ticks and needle remain separate 3D geometry.
        plane(
            &mut g,
            [x, y, 0.474],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            r * 1.68,
            r * 1.68,
            mat,
        );
        for j in 0..12 {
            let a = PI * 0.12 + PI * 1.76 * j as f32 / 11.0;
            let p1 = [x + (r * 0.72) * a.cos(), y + (r * 0.72) * a.sin(), 0.469];
            let p2 = [x + (r * 0.80) * a.cos(), y + (r * 0.80) * a.sin(), 0.469];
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
            [x, y, 0.462],
            [x + r * 0.58 * a.cos(), y + r * 0.58 * a.sin(), 0.462],
            0.004,
            Material::GaugeNeedle,
        );
        cylinder(
            &mut g,
            [x, y, 0.455],
            [x, y, 0.467],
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
    let mut screen = Part::new("cockpit_display");
    bevel_box(
        &mut screen,
        [-0.155, 0.77, 0.405],
        [0.085, 0.91, 0.435],
        0.018,
        Material::MetalDark,
    );
    box_at(
        &mut screen,
        [-0.137, 0.785, 0.398],
        [0.067, 0.895, 0.407],
        Material::Screen,
    );
    box_at(
        &mut screen,
        [-0.115, 0.86, 0.392],
        [-0.055, 0.868, 0.399],
        Material::ScreenGlow,
    );
    box_at(
        &mut screen,
        [-0.115, 0.825, 0.392],
        [-0.02, 0.831, 0.399],
        Material::MetalDark,
    );
    box_at(
        &mut screen,
        [-0.115, 0.805, 0.392],
        [-0.075, 0.811, 0.399],
        Material::Accent,
    );
    for (x, y) in [(0.025, 0.855), (0.025, 0.835), (0.025, 0.815)] {
        box_at(
            &mut screen,
            [x - 0.012, y - 0.003, 0.391],
            [x + 0.012, y + 0.003, 0.399],
            Material::ScreenGlow,
        );
    }
    parts.push(screen);
    for (name, x) in [
        ("vent_left", 0.58),
        ("vent_right", -0.53),
        ("vent_center", -0.22),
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
    let v = normalize(cross(axis, u));
    let point = |x: f32, y: f32| add(c, add(scale(u, x), scale(v, y)));
    let radius = STEERING_GRIP_RADIUS_AUTHORED;
    let mut rim = Vec::with_capacity(33);
    for i in 0..=32 {
        let a = TAU * i as f32 / 32.0;
        let y = (radius * a.sin()).max(-0.105);
        rim.push(point(radius * a.cos(), y));
    }
    tube(&mut p, &rim, 0.014, 8, Material::Steering);
    let marker =
        [0.42 * PI, 0.50 * PI, 0.58 * PI].map(|a| point(radius * a.cos(), radius * a.sin()));
    tube(&mut p, &marker, 0.005, 6, Material::Accent);
    for a in [PI * 0.5, PI * 0.86, PI * 1.14] {
        let d = [a.cos(), a.sin()];
        beam(
            &mut p,
            point(d[0] * 0.045, d[1] * 0.045),
            point(d[0] * 0.132, d[1] * 0.132),
            0.012,
            Material::Metal,
        );
    }
    for side in [-1.0, 1.0] {
        let paddle = add(c, scale(axis, 0.055));
        bevel_box(
            &mut p,
            [
                paddle[0] + side * 0.125 - 0.012,
                paddle[1] - 0.035,
                paddle[2] - 0.012,
            ],
            [
                paddle[0] + side * 0.125 + 0.012,
                paddle[1] + 0.065,
                paddle[2] + 0.012,
            ],
            0.006,
            Material::Metal,
        );
        beam(
            &mut p,
            point(side * 0.092, 0.015),
            [paddle[0] + side * 0.125, paddle[1] + 0.015, paddle[2]],
            0.005,
            Material::MetalDark,
        );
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
        Material::Accent,
    );
    disk(
        &mut p,
        add(c, scale(axis, -0.034)),
        scale(axis, -1.0),
        u,
        0.013,
        12,
        Material::Metal,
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
    for x in [-0.095, 0.095] {
        beam(
            &mut p,
            [x, 0.61, -0.21],
            [x, 0.61, 0.30],
            0.004,
            Material::Accent,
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
    ring(
        &mut g,
        [0.0, 0.652, 0.075],
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        0.022,
        0.032,
        0.008,
        12,
        Material::Accent,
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
    for (name, x, y, width, z) in [
        (
            "pedals_driver",
            PEDAL_CLUTCH_X_AUTHORED,
            0.49,
            0.027,
            PEDAL_CLUTCH_Z_AUTHORED,
        ),
        (
            "pedal_brake",
            PEDAL_BRAKE_X_AUTHORED,
            0.50,
            0.032,
            PEDAL_PIVOT_Z_AUTHORED,
        ),
        (
            "pedal_throttle",
            PEDAL_THROTTLE_X_AUTHORED,
            0.49,
            0.035,
            PEDAL_PIVOT_Z_AUTHORED,
        ),
    ] {
        let mut p = Part::new(name);
        beam(
            &mut p,
            [x, PEDAL_PIVOT_Y_AUTHORED, z],
            [x, y, z + 0.012],
            0.010,
            Material::MetalDark,
        );
        cylinder(
            &mut p,
            [x - 0.020, PEDAL_PIVOT_Y_AUTHORED, z],
            [x + 0.020, PEDAL_PIVOT_Y_AUTHORED, z],
            0.014,
            8,
            Material::Metal,
        );
        let surface = |yy: f32| z - 0.006 + (yy - y) * 0.20;
        let a = [x - width, y, surface(y)];
        let b = [x + width, y, surface(y)];
        let c = [x + width, y + 0.085, surface(y + 0.085)];
        let d = [x - width, y + 0.085, surface(y + 0.085)];
        quad(&mut p, [a, b, c, d], Material::Steering, [0.0, 0.0, -1.0]);
        for (left, right) in [(a, b), (b, c), (c, d), (d, a)] {
            let back_left = add(left, [0.0, 0.0, 0.012]);
            let back_right = add(right, [0.0, 0.0, 0.012]);
            quad(
                &mut p,
                [left, back_left, back_right, right],
                Material::MetalDark,
                [0.0, 0.0, 1.0],
            );
        }
        for j in 0..4 {
            let yy = y + 0.012 + j as f32 * 0.018;
            let zz = surface(yy) - 0.005;
            box_at(
                &mut p,
                [x - width + 0.005, yy, zz - 0.003],
                [x + width - 0.005, yy + 0.005, zz + 0.003],
                Material::Metal,
            );
        }
        beam(
            &mut p,
            [x - width + 0.004, y + 0.080, surface(y + 0.080) - 0.005],
            [x + width - 0.004, y + 0.080, surface(y + 0.080) - 0.005],
            0.0025,
            Material::Accent,
        );
        parts.push(p);
    }
    let mut f = Part::new("footrest_passenger");
    bevel_box(
        &mut f,
        [-0.49, 0.43, 0.25],
        [-0.19, 0.45, 0.35],
        0.018,
        Material::MetalDark,
    );
    for j in 0..4 {
        let z = 0.26 + j as f32 * 0.022;
        box_at(
            &mut f,
            [-0.48, 0.45, z - 0.003],
            [-0.20, 0.457, z + 0.003],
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
        disk(
            &mut p,
            [side * 0.675, 0.60, -0.23],
            [-side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.043,
            16,
            Material::MetalDark,
        );
        for offset in [-0.024, 0.0, 0.024] {
            beam(
                &mut p,
                [side * 0.668, 0.60 + offset, -0.26],
                [side * 0.668, 0.60 + offset, -0.20],
                0.0025,
                Material::Trim,
            );
        }
        beam(
            &mut p,
            [side * 0.65, 0.69, -0.18],
            [side * 0.65, 0.69, 0.20],
            0.004,
            Material::Accent,
        );
        bevel_box(
            &mut p,
            [side.min(0.0) * 0.69 + side.max(0.0) * 0.65, 0.63, 0.10],
            [side.max(0.0) * 0.69 + side.min(0.0) * 0.65, 0.68, 0.23],
            0.012,
            Material::Steering,
        );
        beam(
            &mut p,
            [side * 0.64, 0.65, 0.12],
            [side * 0.64, 0.65, 0.20],
            0.008,
            Material::Metal,
        );
        for z in [0.04, 0.085] {
            box_at(
                &mut p,
                [
                    side.min(0.0) * 0.665 + side.max(0.0) * 0.645,
                    0.70,
                    z - 0.007,
                ],
                [
                    side.max(0.0) * 0.665 + side.min(0.0) * 0.645,
                    0.715,
                    z + 0.007,
                ],
                Material::MetalDark,
            );
        }
        parts.push(p);
    }
}
