//! Three-axis arm IK matching Horizon's `Rz * Ry * Rx` part transform.
//!
//! The older two-axis solver remains in `avatar.rs`; native poses and the Studio export use this
//! solver so the elbow can stay down and out while the palm follows the rotating rim.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub bend: f32,
}

type Matrix = [[f32; 3]; 3];

const UPPER: f32 = 4.0;
const LOWER: f32 = 5.0;

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V, scalar: f32) -> V {
    [a[0] * scalar, a[1] * scalar, a[2] * scalar]
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: V) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: V) -> V {
    let length = length(a);
    if length > 1e-8 {
        mul(a, 1.0 / length)
    } else {
        [0.0; 3]
    }
}

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..3).map(|index| a[row][index] * b[index][column]).sum())
    })
}

fn inverse(m: Matrix) -> Matrix {
    let [a, b, c] = m[0];
    let [d, e, f] = m[1];
    let [g, h, i] = m[2];
    let minor_a = e * i - f * h;
    let minor_b = -(d * i - f * g);
    let minor_c = d * h - e * g;
    let determinant = a * minor_a + b * minor_b + c * minor_c;
    if determinant.abs() < 1e-8 {
        return [[0.0; 3]; 3];
    }
    [
        [
            minor_a / determinant,
            (c * h - b * i) / determinant,
            (b * f - c * e) / determinant,
        ],
        [
            minor_b / determinant,
            (a * i - c * g) / determinant,
            (c * d - a * f) / determinant,
        ],
        [
            minor_c / determinant,
            (b * g - a * h) / determinant,
            (a * e - b * d) / determinant,
        ],
    ]
}

/// Columns are the two bone directions and their cross product.
fn basis(a: V, b: V) -> Matrix {
    let c = cross(a, b);
    [[a[0], b[0], c[0]], [a[1], b[1], c[1]], [a[2], b[2], c[2]]]
}

fn rotate_x(point: V, angle: f32) -> V {
    let (sin, cos) = angle.sin_cos();
    [
        point[0],
        point[1] * cos - point[2] * sin,
        point[1] * sin + point[2] * cos,
    ]
}

fn rotate_z(point: V, angle: f32) -> V {
    let (sin, cos) = angle.sin_cos();
    [
        point[0] * cos - point[1] * sin,
        point[0] * sin + point[1] * cos,
        point[2],
    ]
}

fn bent_point(joint: V, angle: f32, point: V) -> V {
    add(joint, rotate_x(sub(point, joint), angle))
}

/// Solve the driver's arm in model pixels. The negative bend keeps the inner face of the arm
/// toward the wheel; the pole keeps both elbows below the shoulders and slightly outboard.
pub fn arm(side: f32, steering: f32, slim: bool) -> Arm {
    let scale = AVATAR_SCALE / 16.0;
    let grip = steering_grip(steering, side);
    let joint_x = avatar::arm_joint(side, slim);
    let target = [
        (grip[0] - SEAT_X) / scale - side * 5.0,
        (AVATAR_ROOT_Y - grip[1]) / scale - 2.0,
        -(grip[2] - DRIVER_SEAT_Z) / scale,
    ];
    let upper = [joint_x, UPPER, 0.0];
    let upper_length = length(upper);
    let target_length = length(target);
    if target_length < 1e-6 {
        return Arm {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            bend: 0.0,
        };
    }
    let bend_cos = ((target_length * target_length - upper_length * upper_length - LOWER * LOWER)
        / (2.0 * UPPER * LOWER))
        .clamp(-1.0, 1.0);
    let bend = -bend_cos.acos();
    let lower = [0.0, LOWER * bend.cos(), LOWER * bend.sin()];

    // Intersect the elbow circle with the plane perpendicular to the shoulder-to-palm ray,
    // choosing the radial direction closest to the down/out pole.
    let ray = unit(target);
    let along = (upper_length * upper_length - LOWER * LOWER + target_length * target_length)
        / (2.0 * target_length);
    let radius = (upper_length * upper_length - along * along)
        .max(0.0)
        .sqrt();
    let pole = unit([side * 2.0, 8.0, 0.5]);
    let mut radial = sub(pole, mul(ray, dot(pole, ray)));
    if length(radial) < 1e-8 {
        radial = [0.0, 1.0, 0.0];
    } else {
        radial = unit(radial);
    }
    let elbow = add(mul(ray, along), mul(radial, radius));
    let forearm = sub(target, elbow);

    // Map the local bone basis onto the solved world basis. The resulting matrix is the
    // same ZYX Euler rotation used by Horizon and by the Studio preview.
    let rotation = multiply(basis(elbow, forearm), inverse(basis(upper, lower)));
    let y = (-rotation[2][0]).atan2(rotation[0][0].hypot(rotation[1][0]));
    let x = rotation[2][1].atan2(rotation[2][2]);
    let z = rotation[1][0].atan2(rotation[0][0]);
    Arm { x, y, z, bend }
}

/// Position of a point on the solved arm in car coordinates. At `PALM_Y` this is the palm;
/// at `UPPER` it is the elbow. The transform order is deliberately the renderer's order.
pub fn arm_point(side: f32, steering: f32, slim: bool, y: f32) -> V {
    let arm = arm(side, steering, slim);
    let joint = [avatar::arm_joint(side, slim), UPPER, 0.0];
    let point = [joint[0], y, 0.0];
    let point = if y > UPPER {
        bent_point(joint, arm.bend, point)
    } else {
        point
    };
    let point = rotate_z(rotate_y(rotate_x(point, arm.x), arm.y), arm.z);
    [
        SEAT_X + (side * 5.0 + point[0]) * AVATAR_SCALE / 16.0,
        AVATAR_ROOT_Y - (2.0 + point[1]) * AVATAR_SCALE / 16.0,
        DRIVER_SEAT_Z - point[2] * AVATAR_SCALE / 16.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 0.0002, "{a} != {b}");
    }

    #[test]
    fn palms_follow_the_rim_for_wide_and_slim_arms() {
        let mut nonzero_y = false;
        for slim in [false, true] {
            for index in -28..=28 {
                let steering = index as f32 / 28.0;
                for side in [-1.0, 1.0] {
                    let palm = arm_point(side, steering, slim, avatar::PALM_Y);
                    let target = steering_grip(steering, side);
                    for (actual, expected) in palm.into_iter().zip(target) {
                        close(actual, expected);
                    }
                    let solved = arm(side, steering, slim);
                    assert!(solved.x.is_finite() && solved.y.is_finite() && solved.z.is_finite());
                    assert!(solved.bend < 0.0);
                    nonzero_y |= solved.y.abs() > 0.0001;
                }
            }
        }
        assert!(
            nonzero_y,
            "the three-axis solver must use nonzero Y rotation"
        );
    }

    #[test]
    fn elbows_stay_below_the_shoulders() {
        for slim in [false, true] {
            for side in [-1.0, 1.0] {
                for index in -28..=28 {
                    let steering = index as f32 / 28.0;
                    let solved = arm(side, steering, slim);
                    let elbow = arm_point(side, steering, slim, UPPER);
                    let shoulder_y = AVATAR_ROOT_Y - 2.0 * AVATAR_SCALE / 16.0;
                    assert!(elbow[1] < shoulder_y, "{slim} {side} {steering}: {elbow:?}");
                    assert!(solved.bend < 0.0);
                }
            }
        }
    }
}
