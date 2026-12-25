//! Dependency-free rider IK shared by the native pose and the studio's reference avatar.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub x: f32,
    pub z: f32,
    pub bend: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub bend: f32,
}

pub fn arm_joint(side: f32, slim: bool) -> f32 {
    side * if slim { 0.5 } else { 1.0 }
}

pub const PALM_Y: f32 = 9.0;
const ARM_UPPER: f32 = 4.0;
const ARM_LOWER: f32 = PALM_Y - ARM_UPPER;

/// Two-bone IK in model pixels. The palm is four pixels from the shoulder to the elbow and
/// five to the hand; Horizon's elbow is offset inward by one pixel (half a pixel for slim skins).
pub fn arm(side: f32, steering: f32, slim: bool) -> Arm {
    let scale = AVATAR_SCALE / 16.0;
    let grip = steering_grip(steering, side);
    let joint_x = arm_joint(side, slim);
    let x = (grip[0] - SEAT_X) / scale - side * 5.0;
    let y = (AVATAR_ROOT_Y - grip[1]) / scale - 2.0;
    let z = -(grip[2] - SEAT_Z) / scale;
    let planar = (x * x + y * y - joint_x * joint_x).max(0.0).sqrt();
    let turn = joint_x.atan2(planar) - x.atan2(y);
    let distance = planar
        .hypot(z)
        .clamp((ARM_LOWER - ARM_UPPER).abs(), ARM_UPPER + ARM_LOWER);
    let elbow = ((distance * distance - ARM_UPPER * ARM_UPPER - ARM_LOWER * ARM_LOWER)
        / (2.0 * ARM_UPPER * ARM_LOWER))
        .clamp(-1.0, 1.0)
        .acos();
    // Choose the elbow-down solution. The other two-bone solution also reaches the rim,
    // but puts the elbow above the shoulder and folds the forearm across the face.
    let upper =
        (-z).atan2(planar) + (ARM_LOWER * elbow.sin()).atan2(ARM_UPPER + ARM_LOWER * elbow.cos());
    Arm {
        x: -upper,
        z: turn,
        bend: elbow,
    }
}

pub fn foot(driver: bool, right: bool, pedal: f32) -> V {
    let pedal = if pedal.is_finite() {
        pedal.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    if !driver {
        passenger_foot(right)
    } else if !right {
        clutch_contact()
    } else if pedal > 0.0 {
        let brake = pedal_contact(false, 0.0);
        let throttle = pedal_contact(true, pedal);
        lerp(brake, throttle, pedal)
    } else {
        pedal_contact(false, pedal)
    }
}

pub fn foot_reach(_driver: bool, _right: bool, _pedal: f32) -> f32 {
    2.0 * AVATAR_LEG_SCALE
}

pub fn leg(driver: bool, right: bool, pedal: f32) -> Leg {
    let pedal = if pedal.is_finite() {
        pedal.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let seat = if driver { SEAT_X } else { -SEAT_X };
    let target = foot(driver, right, pedal);
    let scale = AVATAR_SCALE / 16.0;
    let joint = if right { -1.9 } else { 1.9 };
    let x = (target[0] - seat) / scale - joint;
    let y = (AVATAR_ROOT_Y - 12.0 * scale - target[1]) / scale;
    let forward = (target[2] - SEAT_Z) / scale - foot_reach(driver, right, pedal);
    let yaw = (-x).atan2(forward);
    let planar = x.hypot(forward);
    let segment = 6.0 * AVATAR_LEG_SCALE;
    let distance = y.hypot(planar).clamp(0.0, segment * 2.0);
    let knee = ((distance * distance - 2.0 * segment * segment) / (2.0 * segment * segment))
        .clamp(-1.0, 1.0)
        .acos();
    let upper = (-planar).atan2(y) - knee * 0.5;
    Leg {
        x: upper,
        y: yaw,
        z: 0.0,
        bend: knee,
    }
}

/// The local point in model pixels when a limb bends about Horizon's x axis. The elbow's
/// lateral pivot is `joint_x`; the legs' x pivot is zero. The point is expressed as if the
/// part's own origin were at zero, before its shoulder/hip transform.
fn bent_point(joint: V, angle: f32, point: V) -> V {
    let (sin, cos) = angle.sin_cos();
    let relative = sub(point, joint);
    add(
        joint,
        [
            relative[0],
            relative[1] * cos - relative[2] * sin,
            relative[1] * sin + relative[2] * cos,
        ],
    )
}

fn rotate_z(point: V, angle: f32) -> V {
    let (sin, cos) = angle.sin_cos();
    [
        point[0] * cos - point[1] * sin,
        point[0] * sin + point[1] * cos,
        point[2],
    ]
}

/// Position of a point on a posed arm, in car coordinates. At y=9 this is the palm; y=4
/// is the elbow. Used by the native pose tests and the seated reference avatar.
pub fn arm_point(side: f32, steering: f32, slim: bool, y: f32) -> V {
    let arm = arm(side, steering, slim);
    let joint = [arm_joint(side, slim), 4.0, 0.0];
    let p = [joint[0], y, 0.0];
    let p = if y > 4.0 {
        bent_point(joint, arm.bend, p)
    } else {
        p
    };
    let p = rotate_z(rotate_x(p, arm.x), arm.z);
    [
        SEAT_X + (side * 5.0 + p[0]) * AVATAR_SCALE / 16.0,
        AVATAR_ROOT_Y - (2.0 + p[1]) * AVATAR_SCALE / 16.0,
        SEAT_Z - p[2] * AVATAR_SCALE / 16.0,
    ]
}

/// Position of an ankle or a foot's front contact in car coordinates. The contact is the
/// front edge of the four-pixel-deep foot, two pixels beyond the ankle.
pub fn leg_point(driver: bool, right: bool, pedal: f32, y: f32, reach: f32) -> V {
    let leg = leg(driver, right, pedal);
    let p = [0.0, y, 0.0];
    let p = if y > 6.0 {
        bent_point([0.0, 6.0, 0.0], leg.bend, p)
    } else {
        p
    };
    let p = scale(p, AVATAR_LEG_SCALE);
    let p = rotate_x(p, leg.x);
    let (sin, cos) = leg.y.sin_cos();
    let x = p[0] * cos + p[2] * sin;
    let z = -p[0] * sin + p[2] * cos;
    let z = z - reach * AVATAR_LEG_SCALE;
    let seat = if driver { SEAT_X } else { -SEAT_X };
    [
        seat + (if right { -1.9 } else { 1.9 } + x) * AVATAR_SCALE / 16.0,
        AVATAR_ROOT_Y - (12.0 + p[1]) * AVATAR_SCALE / 16.0,
        SEAT_Z - z * AVATAR_SCALE / 16.0,
    ]
}

/// Translation and rotation of the split forearm/shin in Horizon's frame-model fallback.
pub fn bend_pose(joint: V, angle: f32) -> (V, f32) {
    let (sin, cos) = angle.sin_cos();
    ([0.0, joint[1] * (1.0 - cos), -joint[1] * sin], angle)
}

/// Horizon's band closes the outer side of a joint; its width/depth ratio is 1 for wide
/// limbs, 0.75 for slim arms (0.7778 for the slim sleeve).
pub fn band_pose(joint: V, angle: f32, aspect: f32) -> (V, f32, V) {
    let (sin, cos) = (angle * 0.5).sin_cos();
    let stretch = 2.0 * sin.abs() * aspect;
    let translation = [
        joint[0] * 0.05,
        joint[1] * (1.0 - stretch * cos),
        -joint[1] * stretch * sin,
    ];
    (translation, angle * 0.5, [0.95, stretch, 0.95])
}
