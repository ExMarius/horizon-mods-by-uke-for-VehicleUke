use crate::{model, vehicle};
use mod_api::{CameraType, ClientHost, ClipBlock, ClipFluid, EntityRef};
use std::sync::Mutex;

const BACK_DISTANCE: f64 = 5.0;
const FRONT_DISTANCE: f64 = 4.0;
const BACK_FOCUS: f64 = 1.5;
const BACK_PITCH: f32 = 10.0;
const FOLLOW_STRENGTH: f32 = 0.35;
const MAX_LOOK: f32 = 120.0;
const NEAR_PADDING: f64 = 0.1;

fn shortest(delta: f32) -> f32 {
    let mut delta = delta % 360.0;
    if delta >= 180.0 {
        delta -= 360.0;
    }
    if delta < -180.0 {
        delta += 360.0;
    }
    delta
}

fn partial(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn rotate([x, z]: [f64; 2], yaw: f32) -> [f64; 2] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [x * cos - z * sin, x * sin + z * cos]
}

fn direction(yaw: f32, pitch: f32) -> [f64; 3] {
    let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
    let (sp, cp) = f64::from(pitch).to_radians().sin_cos();
    [-sy * cp, -sp, cy * cp]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn scale(a: [f64; 3], by: f64) -> [f64; 3] {
    a.map(|v| v * by)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    vehicle: EntityRef,
    original: Option<CameraType>,
    yaw: f32,
    previous_yaw: f32,
    look_yaw: f32,
    look_pitch: f32,
}

impl State {
    fn new(vehicle: EntityRef, yaw: f32, original: CameraType) -> Self {
        Self {
            vehicle,
            original: Some(original),
            yaw,
            previous_yaw: yaw,
            look_yaw: 0.0,
            look_pitch: 0.0,
        }
    }

    fn tick(&mut self, yaw: f32) {
        if !yaw.is_finite() {
            return;
        }
        self.previous_yaw = self.yaw;
        self.yaw += shortest(yaw - self.yaw) * FOLLOW_STRENGTH;
    }

    fn yaw(&self, partial: f32) -> f32 {
        self.previous_yaw + shortest(self.yaw - self.previous_yaw) * partial
    }

    fn view_yaw(&self, partial: f32) -> f32 {
        self.yaw(partial) + self.look_yaw
    }

    fn turn(&mut self, x: f64, y: f64) {
        if x.is_finite() {
            self.look_yaw = (self.look_yaw + x as f32 * 0.15).clamp(-MAX_LOOK, MAX_LOOK);
        }
        if y.is_finite() {
            self.look_pitch = (self.look_pitch + y as f32 * 0.15).clamp(-90.0, 90.0);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
}

fn pose(state: State, at: [f64; 3], kind: CameraType, partial: f32, driver: bool) -> Pose {
    let yaw = state.yaw(partial);
    let view = state.view_yaw(partial);
    if kind == CameraType::ThirdPersonBack {
        return Pose {
            position: [at[0], at[1] + BACK_FOCUS, at[2]],
            yaw: view,
            pitch: (state.look_pitch + BACK_PITCH).clamp(-90.0, 90.0),
        };
    }
    let side = if driver {
        model::SEAT_X
    } else {
        -model::SEAT_X
    };
    let [x, z] = rotate([f64::from(side), f64::from(model::SEAT_Z)], yaw);
    let position = [at[0] + x, at[1] + f64::from(model::AVATAR_EYE_Y), at[2] + z];
    if kind == CameraType::ThirdPersonFront {
        Pose {
            position,
            yaw: view + 180.0,
            pitch: -state.look_pitch,
        }
    } else {
        Pose {
            position,
            yaw: view,
            pitch: state.look_pitch,
        }
    }
}

/// A near-plane cube, as Horizon uses for detached cameras: shorten on the nearest visual hit,
/// rather than moving through a wall when the focal point is shifted from the rider to the car.
fn clipped(
    focus: [f64; 3],
    away: [f64; 3],
    distance: f64,
    mut ray: impl FnMut([f64; 3], [f64; 3]) -> Option<([f64; 3], bool)>,
) -> f64 {
    let mut closest = distance;
    for x in [-NEAR_PADDING, NEAR_PADDING] {
        for y in [-NEAR_PADDING, NEAR_PADDING] {
            for z in [-NEAR_PADDING, NEAR_PADDING] {
                let offset = [x, y, z];
                let from = add(focus, offset);
                let to = add(from, scale(away, distance));
                if let Some((hit, inside)) = ray(from, to) {
                    if inside {
                        return 0.0;
                    }
                    let distance = (0..3)
                        .map(|i| (hit[i] - from[i]).powi(2))
                        .sum::<f64>()
                        .sqrt();
                    if distance.is_finite() {
                        closest = closest.min(distance);
                    }
                }
            }
        }
    }
    closest.max(0.0)
}

fn local_car(host: &dyn ClientHost) -> Option<(EntityRef, f32)> {
    let player = host.local_player()?;
    if host
        .camera_entity()
        .is_some_and(|entity| entity != player.entity())
    {
        return None;
    }
    let vehicle = player.entity().vehicle(host)?;
    if !vehicle::is_car_kind(host, vehicle) && vehicle::car_state(host, vehicle).is_none() {
        return None;
    }
    let yaw = vehicle
        .rotation(host)
        .map(|r| r[0])
        .filter(|yaw| yaw.is_finite())
        .or_else(|| vehicle::car_state(host, vehicle).map(|state| state.motion.yaw))
        .filter(|yaw| yaw.is_finite())?;
    Some((vehicle, yaw))
}

#[derive(Default)]
pub struct Camera(Mutex<Option<State>>);

impl Camera {
    pub fn update(&self, host: &mut dyn ClientHost, tick: bool) {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let Some((vehicle, yaw)) = local_car(host) else {
            if let Some(old) = state.take() {
                if host.local_player().is_some()
                    && let Some(original) = old.original
                {
                    host.set_camera_type(original);
                }
            }
            return;
        };
        if state.as_ref().is_none_or(|state| state.vehicle != vehicle) {
            if let Some(old) = state.take()
                && let Some(original) = old.original
            {
                host.set_camera_type(original);
            }
            let original = host.camera_type();
            *state = Some(State::new(vehicle, yaw, original));
            host.set_camera_type(CameraType::ThirdPersonBack);
        }
        let Some(state) = state.as_mut() else {
            return;
        };
        if tick
            && !host
                .current_screen()
                .is_some_and(|screen| screen.id == "paused")
        {
            state.tick(yaw);
        }
        let view = state.view_yaw(1.0);
        let current = host.local_rotation();
        if current.is_none_or(|[yaw, pitch]| {
            (yaw - view).abs() > 0.0001 || (pitch - state.look_pitch).abs() > 0.0001
        }) {
            let _ = host.set_local_rotation(view, state.look_pitch);
        }
    }

    pub fn turn(&self, x: f64, y: f64) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(state) = state.as_mut() {
            state.turn(x, y);
            true
        } else {
            false
        }
    }

    pub fn manual_perspective(&self) {
        if let Some(state) = self
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_mut()
        {
            state.original = None;
        }
    }

    pub fn pose(&self, host: &dyn ClientHost, frame_partial: f32) -> Option<Pose> {
        let state = *self
            .0
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()?;
        let player = host.local_player()?;
        if host
            .camera_entity()
            .is_some_and(|entity| entity != player.entity())
        {
            return None;
        }
        if player.entity().vehicle(host) != Some(state.vehicle) {
            return None;
        }
        let partial = partial(frame_partial);
        let at = state
            .vehicle
            .position_at(host, partial)
            .or_else(|| state.vehicle.position(host))?;
        if !at.into_iter().all(f64::is_finite) {
            return None;
        }
        let kind = host.camera_type();
        let driver = vehicle::client_driver(host, player.entity(), state.vehicle);
        let mut pose = pose(state, at, kind, partial, driver);
        let distance = match kind {
            CameraType::ThirdPersonBack => BACK_DISTANCE,
            CameraType::ThirdPersonFront => FRONT_DISTANCE,
            CameraType::FirstPerson => 0.0,
        };
        if distance > 0.0 {
            let away = scale(direction(pose.yaw, pose.pitch), -1.0);
            let distance = if let Some(level) = player.level(host) {
                clipped(pose.position, away, distance, |from, to| {
                    level
                        .clip(host, from, to, ClipBlock::Visual, ClipFluid::None)
                        .filter(|hit| !hit.miss)
                        .map(|hit| (hit.location, hit.inside))
                })
            } else {
                distance
            };
            pose.position = add(pose.position, scale(away, distance));
        }
        Some(pose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State::new(
            EntityRef::new(mod_api::WorldEpoch::new(1), 7),
            170.0,
            CameraType::FirstPerson,
        )
    }
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 0.0001, "{a} != {b}");
    }

    #[test]
    fn follows_the_short_way_across_yaw_wrap_and_interpolates() {
        let mut state = state();
        state.tick(-170.0);
        assert!((state.yaw - 177.0).abs() < 0.001);
        assert_eq!(state.previous_yaw, 170.0);
        assert!((state.yaw(0.5) - 173.5).abs() < 0.001);
        state.tick(-170.0);
        assert!((state.yaw - 181.55).abs() < 0.001);
    }

    #[test]
    fn manual_look_is_clamped_and_does_not_change_the_car_yaw() {
        let mut state = state();
        state.turn(1000.0, -1000.0);
        assert_eq!((state.look_yaw, state.look_pitch), (120.0, -90.0));
        state.turn(-2000.0, 2000.0);
        assert_eq!((state.look_yaw, state.look_pitch), (-120.0, 90.0));
        assert_eq!(state.yaw, 170.0);
    }

    #[test]
    fn rear_focus_front_and_first_person_have_distinct_positions() {
        let mut state = state();
        state.yaw = 0.0;
        state.previous_yaw = 0.0;
        let rear = pose(
            state,
            [10.0, 20.0, 30.0],
            CameraType::ThirdPersonBack,
            1.0,
            true,
        );
        assert_eq!(rear.position, [10.0, 21.5, 30.0]);
        assert_eq!((rear.yaw, rear.pitch), (0.0, 10.0));
        let front = pose(
            state,
            [10.0, 20.0, 30.0],
            CameraType::ThirdPersonFront,
            1.0,
            true,
        );
        assert_eq!(front.yaw, 180.0);
        close(front.position[0], 10.0 + f64::from(model::SEAT_X));
        close(front.position[2], 30.0 + f64::from(model::SEAT_Z));
        let first = pose(
            state,
            [10.0, 20.0, 30.0],
            CameraType::FirstPerson,
            1.0,
            true,
        );
        assert_eq!(first.position, front.position);
        assert_eq!((first.yaw, first.pitch), (0.0, 0.0));
        let passenger = pose(
            state,
            [10.0, 20.0, 30.0],
            CameraType::FirstPerson,
            1.0,
            false,
        );
        close(passenger.position[0], 10.0 - f64::from(model::SEAT_X));
        close(passenger.position[2], first.position[2]);
        assert_eq!(
            pose(
                state,
                [10.0, 20.0, 30.0],
                CameraType::ThirdPersonBack,
                1.0,
                false
            )
            .position,
            rear.position
        );
        state.look_pitch = 20.0;
        assert_eq!(
            pose(state, [0.0; 3], CameraType::ThirdPersonFront, 1.0, true).pitch,
            -20.0
        );
    }

    #[test]
    fn camera_ray_follows_horizon_yaw_and_clips_nearest_wall() {
        close(direction(0.0, 0.0)[2], 1.0);
        close(direction(90.0, 0.0)[0], -1.0);
        assert!(direction(0.0, 20.0)[1] < 0.0);
        let focus = [0.0, 1.5, 0.0];
        let away = [0.0, 0.0, -1.0];
        assert_eq!(clipped(focus, away, 5.0, |_, _| None), 5.0);
        assert_eq!(
            clipped(focus, away, 5.0, |from, _| Some((
                [from[0], from[1], from[2] - 2.0],
                false
            ))),
            2.0
        );
        assert_eq!(clipped(focus, away, 5.0, |from, _| Some((from, true))), 0.0);
    }
}
