pub const MAX_FORWARD: f64 = 0.60;
pub const MAX_REVERSE: f64 = -0.24;
pub const ACCELERATION: f64 = 0.035;
pub const REVERSE_ACCELERATION: f64 = 0.022;
pub const BRAKE: f64 = 0.085;
pub const DRAG: f64 = 0.015;
pub const GRAVITY: f64 = 0.08;
pub const TERMINAL_VELOCITY: f64 = -0.75;
pub const STEP_HEIGHT: f64 = 0.60;
pub const MAX_STEER: f64 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub brake: bool,
    pub boost: bool,
}

impl Controls {
    pub const fn from_flags(flags: u8) -> Self {
        Self {
            forward: flags & 1 != 0,
            backward: flags & 2 != 0,
            left: flags & 4 != 0,
            right: flags & 8 != 0,
            brake: flags & 16 != 0,
            boost: flags & 64 != 0,
        }
    }

    pub fn throttle(self) -> i8 {
        i8::from(self.forward) - i8::from(self.backward)
    }

    pub fn steer(self) -> i8 {
        i8::from(self.left) - i8::from(self.right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub speed: f64,
    pub vertical: f64,
    pub yaw: f32,
    pub steering: f32,
    pub grounded: bool,
    pub distance: f64,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            speed: 0.0,
            vertical: 0.0,
            yaw: 0.0,
            steering: 0.0,
            grounded: false,
            distance: 0.0,
        }
    }
}

impl Motion {
    pub fn advance(&mut self, controls: Controls) {
        if controls.brake {
            self.speed = approach(self.speed, 0.0, BRAKE);
        } else if controls.throttle() == 0 || (controls.forward && controls.backward) {
            self.speed = approach(self.speed, 0.0, DRAG);
        } else if controls.forward {
            if self.speed < 0.0 {
                self.speed = approach(self.speed, 0.0, BRAKE);
            } else {
                let maximum = if controls.boost {
                    MAX_FORWARD * 1.2
                } else {
                    MAX_FORWARD
                };
                self.speed = (self.speed + ACCELERATION).min(maximum);
            }
        } else if self.speed > 0.0 {
            self.speed = approach(self.speed, 0.0, BRAKE);
        } else {
            self.speed = (self.speed - REVERSE_ACCELERATION).max(MAX_REVERSE);
        }
        if !controls.boost && self.speed > MAX_FORWARD {
            self.speed = approach(self.speed, MAX_FORWARD, DRAG);
        }
        let steer = f64::from(controls.steer()) * if controls.brake { 0.45 } else { 1.0 };
        self.steering = approach(f64::from(self.steering), steer, 0.20) as f32;
        if self.grounded && self.speed.abs() > 0.01 {
            let factor = (self.speed.abs() / 0.30).min(1.0);
            // Horizon yaw 0 faces south (+Z); positive yaw turns west (-X), i.e. right.
            // The input's strafe is positive for A (left), so it must turn yaw negative.
            let turn = -MAX_STEER * factor * f64::from(self.steering) * self.speed.signum();
            self.yaw = wrap_yaw(self.yaw as f64 + turn);
        }
        self.vertical = if self.grounded {
            0.0
        } else {
            (self.vertical - GRAVITY).max(TERMINAL_VELOCITY)
        };
    }

    pub fn displacement(self) -> [f64; 3] {
        let radians = f64::from(self.yaw).to_radians();
        [
            -radians.sin() * self.speed,
            self.vertical,
            radians.cos() * self.speed,
        ]
    }

    pub fn travel(&mut self, distance: f64) {
        self.distance = (self.distance + distance).rem_euclid(999_999.0);
    }

    pub fn landed(&mut self, requested_y: f64, actual_y: f64) {
        self.grounded = requested_y < 0.0 && actual_y - requested_y > 0.0001;
        if self.grounded {
            self.vertical = 0.0;
        }
    }
}

pub fn wrap_yaw(yaw: f64) -> f32 {
    let yaw = yaw % 360.0;
    (if yaw >= 180.0 {
        yaw - 360.0
    } else if yaw < -180.0 {
        yaw + 360.0
    } else {
        yaw
    }) as f32
}

pub fn approach(value: f64, target: f64, by: f64) -> f64 {
    if value < target {
        (value + by).min(target)
    } else {
        (value - by).max(target)
    }
}

pub fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(flags: u8) -> Controls {
        Controls::from_flags(flags)
    }

    #[test]
    fn flags_match_horizon_input() {
        assert_eq!(
            controls(1 | 4 | 16 | 64),
            Controls {
                forward: true,
                backward: false,
                left: true,
                right: false,
                brake: true,
                boost: true
            }
        );
        assert_eq!(controls(32), Controls::default());
    }

    #[test]
    fn acceleration_reverse_brake_and_neutral_are_bounded() {
        let mut m = Motion {
            grounded: true,
            ..Motion::default()
        };
        for _ in 0..100 {
            m.advance(controls(1));
        }
        assert_eq!(m.speed, MAX_FORWARD);
        for _ in 0..100 {
            m.advance(controls(2));
        }
        assert_eq!(m.speed, MAX_REVERSE);
        for _ in 0..100 {
            m.advance(controls(16));
        }
        assert_eq!(m.speed, 0.0);
        m.speed = 0.3;
        m.advance(controls(0));
        assert_eq!(m.speed, 0.3 - DRAG);
    }

    #[test]
    fn simultaneous_throttle_inputs_are_neutral() {
        let mut m = Motion {
            speed: 0.3,
            grounded: true,
            ..Motion::default()
        };
        m.advance(controls(1 | 2));
        assert!(m.speed < 0.3 && m.speed > 0.0);
    }

    #[test]
    fn steering_reverses_with_reverse_and_does_nothing_while_stopped() {
        let mut m = Motion {
            speed: 0.3,
            grounded: true,
            ..Motion::default()
        };
        m.advance(controls(4));
        assert!(m.yaw < 0.0);
        let mut reverse = Motion {
            speed: -0.3,
            grounded: true,
            steering: 1.0,
            ..Motion::default()
        };
        reverse.advance(controls(4));
        assert!(reverse.yaw > 0.0);
        let mut stopped = Motion {
            grounded: true,
            ..Motion::default()
        };
        stopped.advance(controls(4));
        assert_eq!(stopped.yaw, 0.0);
    }

    #[test]
    fn left_and_right_match_horizon_facing_south() {
        let mut left = Motion {
            speed: 0.3,
            grounded: true,
            steering: 1.0,
            ..Motion::default()
        };
        left.advance(controls(4));
        assert!(left.yaw < 0.0);
        assert!(
            left.displacement()[0] > 0.0,
            "left is east (+X) when facing south"
        );
        let mut right = Motion {
            speed: 0.3,
            grounded: true,
            steering: -1.0,
            ..Motion::default()
        };
        right.advance(controls(8));
        assert!(right.yaw > 0.0);
        assert!(
            right.displacement()[0] < 0.0,
            "right is west (-X) when facing south"
        );
    }

    #[test]
    fn gravity_and_ground_contact_are_stable() {
        let mut m = Motion::default();
        for _ in 0..100 {
            m.advance(controls(0));
        }
        assert_eq!(m.vertical, TERMINAL_VELOCITY);
        m.landed(-0.75, -0.1);
        assert!(m.grounded);
        assert_eq!(m.vertical, 0.0);
        m.advance(controls(0));
        assert_eq!(m.vertical, 0.0);
    }

    #[test]
    fn yaw_wraps_across_both_sides() {
        assert_eq!(wrap_yaw(360.0), 0.0);
        assert_eq!(wrap_yaw(181.0), -179.0);
        assert_eq!(wrap_yaw(-181.0), 179.0);
    }

    #[test]
    fn travel_tracks_signed_actual_movement_and_wraps() {
        let mut motion = Motion::default();
        motion.advance(Controls::from_flags(1));
        assert_eq!(motion.distance, 0.0);
        motion.travel(0.25);
        motion.travel(-0.5);
        assert!((motion.distance - 999_998.75).abs() < 1e-10);
        motion.travel(0.25);
        assert_eq!(motion.distance, 0.0);
    }

    #[test]
    fn displacement_faces_south_at_zero_yaw() {
        let d = Motion {
            speed: 0.5,
            ..Motion::default()
        }
        .displacement();
        assert_eq!(d, [0.0, 0.0, 0.5]);
    }
}
