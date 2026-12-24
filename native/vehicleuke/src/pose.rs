use crate::vehicle;
use mod_api::{ClientHost, EntityRef, FrameModelPoseEdit, PartPose};
use std::{collections::HashMap, sync::Mutex};

/// The rider whose avatar is currently being drawn. The first seat is the driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rider {
    driver: bool,
}

impl Rider {
    fn from_passengers(entity: EntityRef, passengers: Option<&[EntityRef]>) -> Self {
        let driver = match passengers {
            Some(passengers) => passengers
                .iter()
                .position(|&rider| rider == entity)
                .map_or(passengers.is_empty(), |index| index == 0),
            None => true,
        };
        Self { driver }
    }

    pub fn apply(self, model: &mut FrameModelPoseEdit) {
        if let Some(head) = at_bind(model, "head") {
            // Keep the camera's head turn; discard only the crouch offset.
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
        let (arm_x, arm_z, leg_x) = if self.driver {
            (-40.0_f32.to_radians(), 0.34, -68.0_f32.to_radians())
        } else {
            (-30.0_f32.to_radians(), 0.08, -65.0_f32.to_radians())
        };
        for (name, x, y, z) in [
            ("right_arm", arm_x, 0.0, -arm_z),
            ("left_arm", arm_x, 0.0, arm_z),
            ("right_leg", leg_x, 0.06, 0.02),
            ("left_leg", leg_x, -0.06, -0.02),
        ] {
            if let Some(mut pose) = at_bind(model, name) {
                pose.x_rot = x;
                pose.y_rot = y;
                pose.z_rot = z;
                model.set_pose_by_name(name, pose);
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

/// One render scope: `render_player_pre` has a Host; `living_model_posed` does not.
#[derive(Default)]
pub struct Riders(Mutex<HashMap<u32, Rider>>);

impl Riders {
    pub fn begin_frame(&self) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clear();
    }

    pub fn start(&self, id: u32, rider: Option<Rider>) {
        let mut riders = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(rider) = rider {
            riders.insert(id, rider);
        } else {
            riders.remove(&id);
        }
    }

    pub fn end(&self, id: u32) {
        self.0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&id);
    }

    pub fn apply(&self, id: u32, layer: &str, model: &mut FrameModelPoseEdit) {
        if !matches!(
            layer,
            "minecraft:player#main" | "minecraft:player_slim#main"
        ) {
            return;
        }
        let rider = self
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .get(&id)
            .copied();
        if let Some(rider) = rider {
            rider.apply(model);
        }
    }
}

pub fn detect(host: &dyn ClientHost, id: u32, local: bool) -> Option<Rider> {
    let entity = if local {
        host.local_player().map(|player| player.entity())
    } else {
        None
    }
    .or_else(|| host.entity(id))?;
    let vehicle = entity.vehicle(host)?;
    if !vehicle::is_car_kind(host, vehicle) && vehicle::car_state(host, vehicle).is_none() {
        return None;
    }
    Some(Rider::from_passengers(
        entity,
        vehicle.passengers(host).as_deref(),
    ))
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
        Rider { driver: true }.apply(&mut edit);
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
        let leg = edit.pose_by_name("right_leg").unwrap();
        close(leg.x_rot, -68.0_f32.to_radians());
        assert_eq!((leg.x, leg.y, leg.z), (-1.9, 12.0, 0.0));
    }

    #[test]
    fn driver_hands_land_on_both_sides_of_the_steering_rim() {
        let mut edit = model();
        Rider { driver: true }.apply(&mut edit);
        let scale = crate::model::AVATAR_SCALE / 16.0;
        let root_y = 1.501 * crate::model::AVATAR_SCALE + crate::model::DRIVER_ATTACHMENT_Y
            - crate::model::AVATAR_SEAT_OFFSET;
        for (name, side) in [("right_arm", -1.0), ("left_arm", 1.0)] {
            let arm = edit.pose_by_name(name).unwrap();
            let (sin_x, cos_x) = arm.x_rot.sin_cos();
            let (sin_z, cos_z) = arm.z_rot.sin_cos();
            let x = crate::model::SEAT_X + (arm.x - 10.0 * cos_x * sin_z) * scale;
            let y = root_y - (arm.y + 10.0 * cos_x * cos_z) * scale;
            let z = crate::model::SEAT_Z - 10.0 * sin_x * scale;
            assert!((x - crate::model::STEERING_CENTER[0]).signum() == side);
            assert!(
                (x - crate::model::STEERING_CENTER[0]).abs()
                    < crate::model::STEERING_GRIP_RADIUS + 0.02
            );
            assert!((y - crate::model::STEERING_CENTER[1]).abs() < 0.03);
            assert!((z - crate::model::STEERING_CENTER[2]).abs() < 0.03);
        }
    }

    #[test]
    fn passenger_rests_arms_and_keeps_legs_in_footwell() {
        let mut edit = model();
        Rider { driver: false }.apply(&mut edit);
        let arm = edit.pose_by_name("left_arm").unwrap();
        close(arm.x_rot, -30.0_f32.to_radians());
        close(arm.z_rot, 0.08);
        let leg = edit.pose_by_name("left_leg").unwrap();
        close(leg.x_rot, -65.0_f32.to_radians());
        close(leg.y_rot, -0.06);
        close(leg.z_rot, -0.02);
    }

    #[test]
    fn inventory_preview_after_a_world_player_does_not_inherit_the_rider_pose() {
        let riders = Riders::default();
        riders.start(7, Some(Rider { driver: true }));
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
        riders.start(7, Some(Rider { driver: true }));
        riders.start(7, None); // A later canceled/non-rider pre hook clears the same id.
        riders.apply(7, "minecraft:player#main", &mut preview);
        assert_eq!(preview.pose_by_name("right_arm").unwrap().x_rot, 0.7);
    }

    #[test]
    fn only_current_player_body_models_are_edited() {
        let riders = Riders::default();
        riders.start(7, Some(Rider { driver: true }));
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
        riders.start(7, Some(Rider { driver: true }));
        riders.begin_frame();
        riders.apply(7, "minecraft:player#main", &mut edit);
        assert_eq!(edit.pose_by_name("right_arm").unwrap().x_rot, 0.7);
    }
}
