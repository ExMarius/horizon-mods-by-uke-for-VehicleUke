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

fn arm(side: f32, steering: f32, slim: bool) -> model::arm_ik::Arm {
    model::arm_ik::arm(side, steering, slim)
}

fn leg(driver: bool, right: bool, pedal: f32) -> (f32, f32, f32, f32) {
    let leg = model::avatar::leg(driver, right, pedal);
    (leg.x, leg.y, leg.z, leg.bend)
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
        self.apply_model(model, false);
    }

    fn apply_model(self, model: &mut FrameModelPoseEdit, slim: bool) {
        if let Some(mut head) = at_bind(model, "head") {
            head.y_scale = model::AVATAR_HEAD_SCALE_Y;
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
        for (name, side) in [("right_arm", -1.0), ("left_arm", 1.0)] {
            let (x, y, z, bend) = if self.driver {
                let arm = arm(side, self.steering, slim);
                (arm.x, arm.y, arm.z, arm.bend)
            } else {
                (
                    -35.0_f32.to_radians(),
                    0.0,
                    side * 0.08,
                    -28.0_f32.to_radians(),
                )
            };
            if let Some(mut pose) = at_bind(model, name) {
                pose.x_rot = x;
                pose.y_rot = y;
                pose.z_rot = z;
                model.set_pose_by_name(name, pose);
            }
            let joint = [model::avatar::arm_joint(side, slim), 4.0, 0.0];
            let (half, half_overlay, filler, filler_overlay) = if side < 0.0 {
                (
                    "right_forearm",
                    "right_forearm_sleeve",
                    "right_elbow",
                    "right_elbow_sleeve",
                )
            } else {
                (
                    "left_forearm",
                    "left_forearm_sleeve",
                    "left_elbow",
                    "left_elbow_sleeve",
                )
            };
            set_bend(
                model,
                half,
                half_overlay,
                filler,
                filler_overlay,
                joint,
                bend,
                slim,
                true,
            );
        }
        for (name, right) in [("right_leg", true), ("left_leg", false)] {
            let (x, y, z, bend) = leg(self.driver, right, self.pedal);
            if let Some(mut pose) = at_bind(model, name) {
                pose.x_rot = x;
                pose.y_rot = y;
                pose.z_rot = z;
                pose.x_scale = model::AVATAR_LEG_SCALE;
                pose.y_scale = model::AVATAR_LEG_SCALE;
                pose.z_scale = model::AVATAR_LEG_SCALE;
                model.set_pose_by_name(name, pose);
            }
            let (half, half_overlay, filler, filler_overlay) = if right {
                (
                    "right_shin",
                    "right_shin_pants",
                    "right_knee",
                    "right_knee_pants",
                )
            } else {
                (
                    "left_shin",
                    "left_shin_pants",
                    "left_knee",
                    "left_knee_pants",
                )
            };
            set_bend(
                model,
                half,
                half_overlay,
                filler,
                filler_overlay,
                [0.0, 6.0, 0.0],
                bend,
                false,
                false,
            );
        }
    }

    pub fn apply_body(self, pose: &mut PlayerBodyPose, slim: bool) {
        let mut root = PartPose::ZERO;
        root.y = model::AVATAR_ROOT_OFFSET_Y;
        root.x_scale = model::AVATAR_ROOT_SCALE;
        root.y_scale = model::AVATAR_ROOT_SCALE;
        root.z_scale = model::AVATAR_ROOT_SCALE;
        let _ = pose.set_root(root);
        if let (Some(mut head), Some(bind)) = (
            pose.get(HumanoidPart::Head),
            pose.at_rest(HumanoidPart::Head),
        ) {
            head.x = bind.x;
            head.y = bind.y;
            head.z = bind.z;
            head.y_scale = model::AVATAR_HEAD_SCALE_Y;
            let _ = pose.set(HumanoidPart::Head, head);
        }
        if let Some(body) = pose.at_rest(HumanoidPart::Body) {
            let _ = pose.set(HumanoidPart::Body, body);
        }
        for (part, side) in [(HumanoidPart::RightArm, -1.0), (HumanoidPart::LeftArm, 1.0)] {
            if let Some(mut p) = pose.at_rest(part) {
                let (x, y, z, bend) = if self.driver {
                    let a = arm(side, self.steering, slim);
                    (a.x, a.y, a.z, a.bend)
                } else {
                    (
                        -35.0_f32.to_radians(),
                        0.0,
                        side * 0.08,
                        -28.0_f32.to_radians(),
                    )
                };
                p.x_rot = x;
                p.y_rot = y;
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
                p.x_scale = model::AVATAR_LEG_SCALE;
                p.y_scale = model::AVATAR_LEG_SCALE;
                p.z_scale = model::AVATAR_LEG_SCALE;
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

fn set_bend(
    model: &mut FrameModelPoseEdit,
    half: &str,
    overlay: &str,
    filler: &str,
    filler_overlay: &str,
    joint: model::V,
    angle: f32,
    slim: bool,
    arm: bool,
) {
    let (offset, rotation) = model::avatar::bend_pose(joint, angle);
    let mut pose = PartPose::ZERO;
    [pose.x, pose.y, pose.z] = offset;
    pose.x_rot = rotation;
    for name in [half, overlay] {
        if model.index(name).is_some() {
            model.set_pose_by_name(name, pose);
        }
    }
    for (name, aspect) in [
        (filler, if arm && slim { 0.75 } else { 1.0 }),
        (filler_overlay, if arm && slim { 3.5 / 4.5 } else { 1.0 }),
    ] {
        if model.index(name).is_none() {
            continue;
        }
        let (offset, rotation, scale) = model::avatar::band_pose(joint, angle, aspect);
        let mut pose = PartPose::ZERO;
        [pose.x, pose.y, pose.z] = offset;
        pose.x_rot = rotation;
        [pose.x_scale, pose.y_scale, pose.z_scale] = scale;
        if angle == 0.0 {
            pose.x_scale = 0.0;
            pose.y_scale = 0.0;
            pose.z_scale = 0.0;
        }
        model.set_pose_by_name(name, pose);
    }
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
                rider.apply_model(model, layer == "minecraft:player_slim#main");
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
    rider.driver = vehicle::client_driver(host, entity, vehicle);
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
            ("right_forearm", [0.0, 0.0, 0.0]),
            ("left_forearm", [0.0, 0.0, 0.0]),
            ("right_forearm_sleeve", [0.0, 0.0, 0.0]),
            ("left_forearm_sleeve", [0.0, 0.0, 0.0]),
            ("right_elbow", [0.0, 0.0, 0.0]),
            ("left_elbow", [0.0, 0.0, 0.0]),
            ("right_shin", [0.0, 0.0, 0.0]),
            ("left_shin", [0.0, 0.0, 0.0]),
            ("right_shin_pants", [0.0, 0.0, 0.0]),
            ("left_shin_pants", [0.0, 0.0, 0.0]),
            ("right_knee", [0.0, 0.0, 0.0]),
            ("left_knee", [0.0, 0.0, 0.0]),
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

    #[track_caller]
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
        let expected = arm(-1.0, 0.0, false);
        close(right.x_rot, expected.x);
        close(right.y_rot, expected.y);
        close(right.z_rot, expected.z);
        close(left.y_rot, arm(1.0, 0.0, false).y);
        close(left.z_rot, arm(1.0, 0.0, false).z);
        assert_eq!((right.x, right.y, right.z), (-5.0, 2.0, 0.0));
        assert_eq!((left.x, left.y, left.z), (5.0, 2.0, 0.0));
        let (upper, _, _, _) = leg(true, true, 0.0);
        let leg_pose = edit.pose_by_name("right_leg").unwrap();
        close(leg_pose.x_rot, upper);
        assert_eq!((leg_pose.x, leg_pose.y, leg_pose.z), (-1.9, 12.0, 0.0));
        let forearm = edit.pose_by_name("right_forearm").unwrap();
        close(forearm.x_rot, expected.bend);
        let shin = edit.pose_by_name("right_shin").unwrap();
        close(shin.x_rot, leg(true, true, 0.0).3);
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
                    let (sy, cy) = arm.y.sin_cos();
                    let (sz, cz) = arm.z.sin_cos();
                    let y_rx = 4.0 * cx + 5.0 * (cx * cb - sx * sb);
                    let z_rx = -4.0 * sx - 5.0 * (sx * cb + cx * sb);
                    let x_ry = joint_x * cy + z_rx * sy;
                    let z_ry = -joint_x * sy + z_rx * cy;
                    let x = x_ry * cz - y_rx * sz;
                    let y = x_ry * sz + y_rx * cz;
                    let world = [
                        model::SEAT_X + (side * 5.0 + x) * scale,
                        model::AVATAR_ROOT_Y - (2.0 + y) * scale,
                        model::DRIVER_SEAT_Z - z_ry * scale,
                    ];
                    let target = model::steering_grip(steering, side);
                    for (a, b) in world.into_iter().zip(target) {
                        close(a, b);
                    }
                    for (a, b) in
                        model::arm_ik::arm_point(side, steering, slim, model::avatar::PALM_Y)
                            .into_iter()
                            .zip(target)
                    {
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
            let segment = 6.0 * model::AVATAR_LEG_SCALE;
            let y = segment * cx + segment * cb;
            let z = -segment * sx - segment * sb;
            let x = z * yaw.sin();
            let forward = -z * yaw.cos();
            let world = [
                model::SEAT_X + (-1.9 + x) * scale,
                model::AVATAR_ROOT_Y - (12.0 + y) * scale,
                model::SEAT_Z + (forward + 2.0 * model::AVATAR_LEG_SCALE) * scale,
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
            let shared = model::avatar::leg_point(true, true, pedal, 12.0, 2.0);
            for (a, b) in shared.into_iter().zip(target) {
                close(a, b);
            }
        }
    }

    #[test]
    fn left_foot_reaches_the_clutch_without_crossing_the_right_foot() {
        let target = model::clutch_contact();
        for pedal in [-1.0, 0.0, 1.0] {
            let left = model::avatar::leg_point(true, false, pedal, 12.0, 2.0);
            for (a, b) in left.into_iter().zip(target) {
                close(a, b);
            }
            let right = model::avatar::leg_point(true, true, pedal, 12.0, 2.0);
            assert!(left[0] - right[0] > 0.18);
        }
    }

    #[test]
    fn passenger_rests_arms_and_keeps_legs_in_footwell() {
        let mut edit = model();
        Rider::new(false).apply(&mut edit);
        let arm = edit.pose_by_name("left_arm").unwrap();
        close(arm.x_rot, -35.0_f32.to_radians());
        close(arm.z_rot, 0.08);
        let (upper, yaw, roll, _) = leg(false, false, 0.0);
        let leg = edit.pose_by_name("left_leg").unwrap();
        close(leg.x_rot, upper);
        close(leg.y_rot, yaw);
        close(leg.z_rot, roll);
        assert!(yaw < 0.0);
        let right = model::avatar::leg_point(false, true, 0.0, 12.0, 2.0);
        let left = model::avatar::leg_point(false, false, 0.0, 12.0, 2.0);
        for (a, b) in right.into_iter().zip(model::passenger_foot(true)) {
            close(a, b);
        }
        for (a, b) in left.into_iter().zip(model::passenger_foot(false)) {
            close(a, b);
        }
        assert!(left[0] - right[0] > 0.18);
    }

    #[test]
    fn inventory_preview_after_a_world_player_does_not_inherit_the_rider_pose() {
        let riders = Riders::default();
        riders.start(7, Some(Rider::new(true)));
        let mut world = model();
        riders.apply(7, "minecraft:player#main", &mut world);
        close(
            world.pose_by_name("right_arm").unwrap().x_rot,
            arm(-1.0, 0.0, false).x,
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
            arm(-1.0, 0.0, true).x,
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
