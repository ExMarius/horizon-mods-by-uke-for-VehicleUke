use crate::{model, vehicle};
use mod_api::{
    ClientHost, EntityRef, FrameModelPoseEdit, HumanoidPart, PartPose, PlayerBodyPose, PlayerRef,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
};

/// The rider whose avatar is currently being drawn. The first seat is the driver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rider {
    driver: bool,
    steering: f32,
    pedal: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Arm {
    x: f32,
    z: f32,
    bend: f32,
}

fn interpolate(previous: f32, current: f32, partial: f32) -> f32 {
    let current = if current.is_finite() { current } else { 0.0 };
    let previous = if previous.is_finite() {
        previous
    } else {
        current
    };
    let partial = if partial.is_finite() {
        partial.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (previous + (current - previous) * partial).clamp(-1.0, 1.0)
}

/// Two-bone inverse kinematics in model pixels. The arm is four pixels to the elbow and six
/// to the palm; the palm follows the actual rotated grip, not a fixed hand animation.
fn arm(side: f32, steering: f32, slim: bool) -> Arm {
    let scale = model::AVATAR_SCALE / 16.0;
    let grip = model::steering_grip(steering, side);
    let joint_x = side * if slim { 0.5 } else { 1.0 };
    let x = (grip[0] - model::SEAT_X) / scale - side * 5.0;
    let y = (model::AVATAR_ROOT_Y - grip[1]) / scale - 2.0;
    let z = -(grip[2] - model::SEAT_Z) / scale;
    let planar = (x * x + y * y - joint_x * joint_x).max(0.0).sqrt();
    let turn = joint_x.atan2(planar) - x.atan2(y);
    let distance = planar.hypot(z).clamp(2.0, 10.0);
    let elbow = ((distance * distance - 16.0 - 36.0) / 48.0)
        .clamp(-1.0, 1.0)
        .acos();
    let upper = (-z).atan2(planar) - (6.0 * elbow.sin()).atan2(4.0 + 6.0 * elbow.cos());
    Arm {
        x: -upper,
        z: turn,
        bend: -elbow,
    }
}

fn leg(driver: bool, right: bool, pedal: f32) -> (f32, f32, f32, f32) {
    let pedal = if pedal.is_finite() {
        pedal.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let seat = if driver {
        model::SEAT_X
    } else {
        -model::SEAT_X
    };
    let target = if !driver {
        [seat, 0.5625, 0.576]
    } else if !right {
        [
            model::PEDAL_CLUTCH_X_AUTHORED * model::BODY_X_SCALE,
            0.53 * model::BODY_Y_SCALE,
            model::PEDAL_PIVOT_Z_AUTHORED * model::BODY_Z_SCALE,
        ]
    } else if pedal > 0.0 {
        let brake = model::pedal_contact(false, 0.0);
        let throttle = model::pedal_contact(true, pedal);
        std::array::from_fn(|i| brake[i] + (throttle[i] - brake[i]) * pedal)
    } else {
        model::pedal_contact(false, pedal)
    };
    let scale = model::AVATAR_SCALE / 16.0;
    let joint = if right { -1.9 } else { 1.9 };
    let x = (target[0] - seat) / scale - joint;
    let y = (model::AVATAR_ROOT_Y - 12.0 * scale - target[1]) / scale;
    // The foot extends beyond the ankle; the throttle uses its forward edge as it is pressed.
    let reach = 2.5
        + if driver && right {
            0.75 * pedal.max(0.0)
        } else {
            0.0
        };
    let forward = (target[2] - model::SEAT_Z) / scale - reach;
    let yaw = (-x).atan2(forward);
    let planar = x.hypot(forward);
    let distance = y.hypot(planar).clamp(0.0, 12.0);
    let knee = ((distance * distance - 72.0) / 72.0)
        .clamp(-1.0, 1.0)
        .acos();
    let upper = (-planar).atan2(y) - knee * 0.5;
    (upper, yaw, 0.0, knee)
}

impl Rider {
    fn new(driver: bool) -> Self {
        Self {
            driver,
            steering: 0.0,
            pedal: 0.0,
        }
    }

    fn from_passengers(entity: EntityRef, passengers: Option<&[EntityRef]>) -> Self {
        let driver = match passengers {
            Some(passengers) => passengers
                .iter()
                .position(|&rider| rider == entity)
                .map_or(passengers.is_empty(), |index| index == 0),
            None => true,
        };
        Self::new(driver)
    }

    pub fn apply(self, model: &mut FrameModelPoseEdit) {
        if let Some(head) = at_bind(model, "head") {
            model.set_pose_by_name("head", head);
        }
        if let Some(mut body) = at_bind(model, "body") {
            if let Some(bind) = model.initial_pose_by_name("body") {
                body.x_rot = bind.x_rot;
                body.y_rot = bind.y_rot;
                body.z_rot = bind.z_rot;
            }
            model.set_pose_by_name("body", body);
        }
        let (arm_x, arm_z) = if self.driver {
            (-40.0_f32.to_radians(), 0.34)
        } else {
            (-30.0_f32.to_radians(), 0.08)
        };
        for (name, side) in [("right_arm", -1.0), ("left_arm", 1.0)] {
            if let Some(mut pose) = at_bind(model, name) {
                pose.x_rot = arm_x - side * self.steering * 8.0_f32.to_radians();
                pose.y_rot = 0.0;
                pose.z_rot = side * arm_z;
                model.set_pose_by_name(name, pose);
            }
        }
        for (name, right) in [("right_leg", true), ("left_leg", false)] {
            if let Some(mut pose) = at_bind(model, name) {
                let (x, y, z, _) = leg(self.driver, right, self.pedal);
                pose.x_rot = x;
                pose.y_rot = y;
                pose.z_rot = z;
                model.set_pose_by_name(name, pose);
            }
        }
    }

    pub fn apply_body(self, pose: &mut PlayerBodyPose, slim: bool) {
        let mut root = PartPose::ZERO;
        root.y = model::AVATAR_ROOT_OFFSET_Y;
        root.x_scale = model::AVATAR_SCALE;
        root.y_scale = model::AVATAR_SCALE;
        root.z_scale = model::AVATAR_SCALE;
        let _ = pose.set_root(root);
        if let (Some(mut head), Some(bind)) = (
            pose.get(HumanoidPart::Head),
            pose.at_rest(HumanoidPart::Head),
        ) {
            head.x = bind.x;
            head.y = bind.y;
            head.z = bind.z;
            let _ = pose.set(HumanoidPart::Head, head);
        }
        if let Some(body) = pose.at_rest(HumanoidPart::Body) {
            let _ = pose.set(HumanoidPart::Body, body);
        }
        for (part, side) in [(HumanoidPart::RightArm, -1.0), (HumanoidPart::LeftArm, 1.0)] {
            if let Some(mut p) = pose.at_rest(part) {
                let (x, z, bend) = if self.driver {
                    let a = arm(side, self.steering, slim);
                    (a.x, a.z, a.bend)
                } else {
                    (-35.0_f32.to_radians(), side * 0.08, -28.0_f32.to_radians())
                };
                p.x_rot = x;
                p.y_rot = 0.0;
                p.z_rot = z;
                let _ = pose.set(part, p);
                let _ = pose.set_bend(part, 0.0, bend);
            }
        }
        for (part, right) in [
            (HumanoidPart::RightLeg, true),
            (HumanoidPart::LeftLeg, false),
        ] {
            if let Some(mut p) = pose.at_rest(part) {
                let (x, y, z, bend) = leg(self.driver, right, self.pedal);
                p.x_rot = x;
                p.y_rot = y;
                p.z_rot = z;
                let _ = pose.set(part, p);
                let _ = pose.set_bend(part, 0.0, bend);
            }
        }
    }
}

fn at_bind(model: &FrameModelPoseEdit, name: &str) -> Option<PartPose> {
    let mut pose = model.pose_by_name(name)?;
    if let Some(bind) = model.initial_pose_by_name(name) {
        pose.x = bind.x;
        pose.y = bind.y;
        pose.z = bind.z;
    }
    Some(pose)
}

/// The model hook is a fallback for players whose UUID is unavailable to `set_player_pose`.
#[derive(Default)]
struct RiderScope {
    riders: HashMap<u32, Rider>,
    posed: HashSet<u32>,
}

#[derive(Default)]
pub struct Riders(Mutex<RiderScope>);

impl Riders {
    pub fn begin_frame(&self) {
        let mut scope = self.0.lock().unwrap_or_else(|error| error.into_inner());
        scope.riders.clear();
        scope.posed.clear();
    }

    pub fn start(&self, id: u32, rider: Option<Rider>) {
        let mut scope = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(rider) = rider {
            scope.riders.insert(id, rider);
        } else {
            scope.riders.remove(&id);
        }
    }

    pub fn mark_posed(&self, id: u32) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .posed
            .insert(id);
    }

    pub fn end(&self, id: u32) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .riders
            .remove(&id);
    }

    pub fn apply(&self, id: u32, layer: &str, model: &mut FrameModelPoseEdit) {
        if !matches!(
            layer,
            "minecraft:player#main" | "minecraft:player_slim#main"
        ) {
            return;
        }
        let scope = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if !scope.posed.contains(&id) {
            if let Some(rider) = scope.riders.get(&id) {
                rider.apply(model);
            }
        }
    }
}

pub fn detect(host: &dyn ClientHost, id: u32, local: bool, partial: f32) -> Option<Rider> {
    let entity = if local {
        host.local_player().map(|player| player.entity())
    } else {
        None
    }
    .or_else(|| host.entity(id))?;
    let vehicle = entity.vehicle(host)?;
    let state = vehicle::car_state(host, vehicle);
    if !vehicle::is_car_kind(host, vehicle) && state.is_none() {
        return None;
    }
    let mut rider = Rider::from_passengers(entity, vehicle.passengers(host).as_deref());
    if let Some(state) = state {
        rider.steering = interpolate(state.previous_steering, state.motion.steering, partial);
        rider.pedal = interpolate(state.previous_pedal, state.pedal, partial);
    }
    Some(rider)
}

pub fn slim(host: &dyn ClientHost, player: PlayerRef, local: bool) -> bool {
    if local && let Some((_, slim)) = host.local_player_arm_skin() {
        return slim;
    }
    host.client_session()
        .client_player_skins()
        .is_some_and(|skins| {
            skins
                .entries
                .iter()
                .any(|skin| skin.uuid == player.uuid() && skin.slim)
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BodyYaw {
    current: f32,
    previous: f32,
}

impl BodyYaw {
    fn new(yaw: f32) -> Self {
        Self {
            current: yaw,
            previous: yaw,
        }
    }

    fn update(&mut self, yaw: f32, tick: bool) {
        if self.current == yaw {
            if tick {
                self.previous = self.current;
            }
            return;
        }
        let mut difference = (yaw - self.current) % 360.0;
        if difference >= 180.0 {
            difference -= 360.0;
        } else if difference < -180.0 {
            difference += 360.0;
        }
        self.previous = yaw - difference;
        self.current = yaw;
    }
}

#[derive(Default)]
pub struct Local(Mutex<Option<(EntityRef, BodyYaw)>>);

impl Local {
    /// The general car is not a living mount. Match only the body to the car; the camera and
    /// head keep the player's own view. Run after the client tick and again before drawing,
    /// since Horizon resets the body and head in its own model tick.
    pub fn align(&self, host: &mut dyn ClientHost, tick: bool) {
        let vehicle = host
            .local_player()
            .and_then(|player| player.entity().vehicle(host));
        let Some(vehicle) = vehicle.filter(|vehicle| {
            vehicle::is_car_kind(host, *vehicle) || vehicle::car_state(host, *vehicle).is_some()
        }) else {
            *self.0.lock().unwrap_or_else(|error| error.into_inner()) = None;
            return;
        };
        let yaw = vehicle
            .rotation(host)
            .map(|rotation| rotation[0])
            .filter(|yaw| yaw.is_finite())
            .or_else(|| vehicle::car_state(host, vehicle).map(|state| state.motion.yaw))
            .filter(|yaw| yaw.is_finite());
        if let Some(yaw) = yaw {
            let mut last = self.0.lock().unwrap_or_else(|error| error.into_inner());
            let body = match last.as_mut().filter(|(id, _)| *id == vehicle) {
                Some((_, body)) => {
                    body.update(yaw, tick);
                    *body
                }
                None => {
                    let body = BodyYaw::new(yaw);
                    *last = Some((vehicle, body));
                    body
                }
            };
            let _ = host.set_local_body_yaw_previous(body.previous);
            let _ = host.set_local_body_yaw(body.current);
        }
        if let Some([view, _]) = host.local_rotation() {
            if view.is_finite() {
                // The camera's yaw is the player's input, never the car's rotation. Setting
                // only the current head leaves Horizon's previous-tick head interpolation.
                let _ = host.set_local_head_yaw(view);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> FrameModelPoseEdit {
        let parts = [
            ("head", [0.0, 0.0, 0.0]),
            ("body", [0.0, 0.0, 0.0]),
            ("right_arm", [-5.0, 2.0, 0.0]),
            ("left_arm", [5.0, 2.0, 0.0]),
            ("right_leg", [-1.9, 12.0, 0.0]),
            ("left_leg", [1.9, 12.0, 0.0]),
        ];
        FrameModelPoseEdit::new(
            parts
                .into_iter()
                .map(|(name, [x, y, z])| {
                    let bind = PartPose::offset(x, y, z);
                    let mut posed = bind;
                    posed.x_rot = 0.7;
                    posed.y_rot = 0.4;
                    posed.z_rot = 0.2;
                    posed.y += 4.0;
                    posed.z += 2.0;
                    (name.to_owned(), posed, bind)
                })
                .collect(),
        )
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 0.0001, "{a} != {b}");
    }

    #[test]
    fn local_body_interpolates_car_yaw_without_replacing_previous_on_repeated_frames() {
        let mut yaw = BodyYaw::new(170.0);
        yaw.update(170.0, false);
        assert_eq!(
            yaw,
            BodyYaw {
                current: 170.0,
                previous: 170.0
            }
        );
        yaw.update(-170.0, true);
        assert_eq!(
            yaw,
            BodyYaw {
                current: -170.0,
                previous: -190.0
            }
        );
        yaw.update(-170.0, false);
        assert_eq!(
            yaw,
            BodyYaw {
                current: -170.0,
                previous: -190.0
            }
        );
        yaw.update(-170.0, true);
        assert_eq!(
            yaw,
            BodyYaw {
                current: -170.0,
                previous: -170.0
            }
        );
        yaw.update(-150.0, true);
        assert_eq!(
            yaw,
            BodyYaw {
                current: -150.0,
                previous: -170.0
            }
        );
    }

    #[test]
    fn passenger_order_selects_the_driver_and_handles_missing_packet_entries() {
        let entity = |id| EntityRef::new(mod_api::WorldEpoch::new(1), id);
        let driver = entity(7);
        let passenger = entity(8);
        assert!(Rider::from_passengers(driver, Some(&[driver, passenger])).driver);
        assert!(!Rider::from_passengers(passenger, Some(&[driver, passenger])).driver);
        assert!(Rider::from_passengers(driver, None).driver);
        assert!(Rider::from_passengers(driver, Some(&[])).driver);
        assert!(!Rider::from_passengers(passenger, Some(&[driver])).driver);
    }

    #[test]
    fn driver_reaches_wheel_without_changing_head_turn() {
        let mut edit = model();
        Rider::new(true).apply(&mut edit);
        let head = edit.pose_by_name("head").unwrap();
        assert_eq!((head.x, head.y, head.z), (0.0, 0.0, 0.0));
        assert_eq!((head.x_rot, head.y_rot, head.z_rot), (0.7, 0.4, 0.2));
        let body = edit.pose_by_name("body").unwrap();
        assert_eq!((body.x_rot, body.y_rot, body.z_rot), (0.0, 0.0, 0.0));
        let right = edit.pose_by_name("right_arm").unwrap();
        let left = edit.pose_by_name("left_arm").unwrap();
        close(right.x_rot, -40.0_f32.to_radians());
        close(right.z_rot, -0.34);
        close(left.z_rot, 0.34);
        assert_eq!((right.x, right.y, right.z), (-5.0, 2.0, 0.0));
        assert_eq!((left.x, left.y, left.z), (5.0, 2.0, 0.0));
        let (upper, _, _, _) = leg(true, true, 0.0);
        let leg = edit.pose_by_name("right_leg").unwrap();
        close(leg.x_rot, upper);
        assert_eq!((leg.x, leg.y, leg.z), (-1.9, 12.0, 0.0));
    }

    #[test]
    fn driver_hands_land_on_both_sides_of_the_rotating_rim() {
        let scale = model::AVATAR_SCALE / 16.0;
        for slim in [false, true] {
            for steering in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                for side in [-1.0, 1.0] {
                    let arm = arm(side, steering, slim);
                    let joint_x = side * if slim { 0.5 } else { 1.0 };
                    let (sx, cx) = (-arm.x).sin_cos();
                    let (sb, cb) = (-arm.bend).sin_cos();
                    let (sz, cz) = arm.z.sin_cos();
                    let y = 4.0 * cx + 6.0 * (cx * cb - sx * sb);
                    let z = -4.0 * sx - 6.0 * (sx * cb + cx * sb);
                    let x = joint_x * cz - y * sz;
                    let world = [
                        model::SEAT_X + (side * 5.0 + x) * scale,
                        model::AVATAR_ROOT_Y - (2.0 + joint_x * sz + y * cz) * scale,
                        model::SEAT_Z - z * scale,
                    ];
                    let target = model::steering_grip(steering, side);
                    for (a, b) in world.into_iter().zip(target) {
                        close(a, b);
                    }
                }
            }
        }
    }

    #[test]
    fn right_foot_tracks_the_brake_and_throttle_contact() {
        let scale = model::AVATAR_SCALE / 16.0;
        for pedal in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let (upper, yaw, _, knee) = leg(true, true, pedal);
            let (sx, cx) = (-upper).sin_cos();
            let (sb, cb) = (-(upper + knee)).sin_cos();
            let y = 6.0 * cx + 6.0 * cb;
            let z = -6.0 * sx - 6.0 * sb;
            let x = z * yaw.sin();
            let forward = -z * yaw.cos();
            let world = [
                model::SEAT_X + (-1.9 + x) * scale,
                model::AVATAR_ROOT_Y - (12.0 + y) * scale,
                model::SEAT_Z + (forward + 2.5 + 0.75 * pedal.max(0.0)) * scale,
            ];
            let brake = model::pedal_contact(false, pedal.min(0.0));
            let throttle = model::pedal_contact(true, pedal.max(0.0));
            let target = if pedal > 0.0 {
                std::array::from_fn(|i| brake[i] + (throttle[i] - brake[i]) * pedal)
            } else {
                brake
            };
            for (a, b) in world.into_iter().zip(target) {
                close(a, b);
            }
        }
    }

    #[test]
    fn passenger_rests_arms_and_keeps_legs_in_footwell() {
        let mut edit = model();
        Rider::new(false).apply(&mut edit);
        let arm = edit.pose_by_name("left_arm").unwrap();
        close(arm.x_rot, -30.0_f32.to_radians());
        close(arm.z_rot, 0.08);
        let (upper, yaw, roll, _) = leg(false, false, 0.0);
        let leg = edit.pose_by_name("left_leg").unwrap();
        close(leg.x_rot, upper);
        close(leg.y_rot, yaw);
        close(leg.z_rot, roll);
        assert!(yaw > 0.0);
    }

    #[test]
    fn inventory_preview_after_a_world_player_does_not_inherit_the_rider_pose() {
        let riders = Riders::default();
        riders.start(7, Some(Rider::new(true)));
        let mut world = model();
        riders.apply(7, "minecraft:player#main", &mut world);
        close(
            world.pose_by_name("right_arm").unwrap().x_rot,
            -40.0_f32.to_radians(),
        );
        riders.end(7);
        let mut preview = model();
        riders.apply(7, "minecraft:player#main", &mut preview);
        assert_eq!(preview.pose_by_name("right_arm").unwrap().x_rot, 0.7);
        riders.start(7, Some(Rider::new(true)));
        riders.start(7, None); // A later canceled/non-rider pre hook clears the same id.
        riders.apply(7, "minecraft:player#main", &mut preview);
        assert_eq!(preview.pose_by_name("right_arm").unwrap().x_rot, 0.7);
    }

    #[test]
    fn only_current_player_body_models_are_edited() {
        let riders = Riders::default();
        riders.start(7, Some(Rider::new(true)));
        let mut edit = model();
        riders.apply(8, "minecraft:player#main", &mut edit);
        riders.apply(7, "minecraft:zombie#main", &mut edit);
        assert_eq!(edit.pose_by_name("right_arm").unwrap().x_rot, 0.7);
        riders.apply(7, "minecraft:player_slim#main", &mut edit);
        close(
            edit.pose_by_name("right_arm").unwrap().x_rot,
            -40.0_f32.to_radians(),
        );
        riders.end(7);
        let mut edit = model();
        riders.apply(7, "minecraft:player#main", &mut edit);
        assert_eq!(edit.pose_by_name("right_arm").unwrap().x_rot, 0.7);
        riders.start(7, Some(Rider::new(true)));
        riders.begin_frame();
        riders.apply(7, "minecraft:player#main", &mut edit);
        assert_eq!(edit.pose_by_name("right_arm").unwrap().x_rot, 0.7);
    }
}
