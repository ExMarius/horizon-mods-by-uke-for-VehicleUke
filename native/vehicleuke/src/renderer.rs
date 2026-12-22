use crate::state::{CAR_STATE, CarState};
use mod_api::{
    AttachmentHolder, BlockEntityDrawContext, ClientHost, CubeFace, EntityRef, EntityRenderState,
    EntityRenderStateModifier, EntityRenderStateValues, EntityRenderer, Tag,
};

pub struct Car;
pub struct CarStateModifier;

const SPEED: &str = "vehicleuke:speed";
const DISTANCE: &str = "vehicleuke:distance";
const STEER: &str = "vehicleuke:steering";

// The entity draw context looks up atlas keys verbatim. Vanilla sprites in this atlas are
// `block/...` (not `minecraft:block/...`). Horizon's own white texel is always present and
// lets us tint geometry without depending on a resource pack or a wool sprite being loaded.
const SOLID: &str = "horizon/white";
const FALLBACK: &str = "block/white_wool";
const WHITE_UV: [f32; 4] = [8.0; 4];

const BODY: u32 = 0xD63232;
const BODY_DARK: u32 = 0xA92029;
const TRIM: u32 = 0x17202A;
const WINDOW: u32 = 0x285572;
const TIRE: u32 = 0x11161C;
const TREAD: u32 = 0x343E49;
const RIM: u32 = 0x535F6C;
const HUB: u32 = 0xB8C6D0;
const HEADLIGHT: u32 = 0xFFF0A8;
const TAIL: u32 = 0xFF4938;
const PLATE: u32 = 0xE8EEF1;

const WHEEL_RADIUS: f32 = 0.29;
const WHEEL_Y: f32 = WHEEL_RADIUS;
const WHEEL_X: f32 = 0.82;
const WHEEL_Z: f32 = 0.78;
const WHEEL_WIDTH: f32 = 0.15;
const WHEEL_SEGMENTS: usize = 16;
const STEER_ANGLE: f32 = 28.0;

impl EntityRenderStateModifier for CarStateModifier {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        // A first frame can precede the attachment snapshot. A malformed or temporarily
        // unavailable snapshot must not disable animation until a resource reload.
        let state = host
            .attachment_query(CAR_STATE.namespace, CAR_STATE.name)
            .query(&CAR_STATE)
            .ok()
            .and_then(|query| query.get(AttachmentHolder::Entity(entity)).ok().flatten())
            .unwrap_or_else(CarState::default);
        values.set(SPEED, Tag::Double(state.motion.speed.to_bits()));
        values.set(DISTANCE, Tag::Double(state.motion.distance.to_bits()));
        values.set(STEER, Tag::Float(state.motion.steering.to_bits()));
        Ok(())
    }
}

fn cube(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3], color: u32) {
    for sprite in [SOLID, FALLBACK] {
        let face = Some(CubeFace::new(sprite).with_uv(WHITE_UV));
        if draw.cube(
            from.map(|value| value * 16.0),
            to.map(|value| value * 16.0),
            [face; 6],
            color,
        ) {
            return;
        }
    }
}

fn quad(draw: &mut dyn BlockEntityDrawContext, corners: [[f32; 3]; 4], color: u32) {
    for sprite in [SOLID, FALLBACK] {
        if draw.quad(sprite, corners, WHITE_UV, color) {
            return;
        }
    }
}

fn box_at(draw: &mut dyn BlockEntityDrawContext, min: [f32; 3], max: [f32; 3], color: u32) {
    cube(draw, min, max, color);
}

fn mirrored(draw: &mut dyn BlockEntityDrawContext, min: [f32; 3], max: [f32; 3], color: u32) {
    box_at(draw, min, max, color);
    box_at(
        draw,
        [-max[0], min[1], min[2]],
        [-min[0], max[1], max[2]],
        color,
    );
}

fn double_value(state: &EntityRenderState, key: &str) -> f64 {
    state
        .values
        .get(key)
        .and_then(|value| match value {
            Tag::Double(bits) => Some(f64::from_bits(*bits)),
            _ => None,
        })
        .filter(|value| value.is_finite())
        .unwrap_or(0.0)
}

fn steering(state: &EntityRenderState) -> f32 {
    state
        .values
        .get(STEER)
        .and_then(|value| match value {
            Tag::Float(bits) => Some(f32::from_bits(*bits)),
            _ => None,
        })
        .filter(|value| value.is_finite())
        .unwrap_or(0.0)
        .clamp(-1.0, 1.0)
}

fn wheel_spin(distance: f64, speed: f64, partial: f32) -> f32 {
    let partial = if partial.is_finite() {
        f64::from(partial.clamp(0.0, 1.0))
    } else {
        0.0
    };
    let distance = if distance.is_finite() { distance } else { 0.0 };
    let speed = if speed.is_finite() { speed } else { 0.0 };
    let degrees_per_block = 360.0 / (2.0 * std::f64::consts::PI * f64::from(WHEEL_RADIUS));
    ((distance + speed * partial) * degrees_per_block).rem_euclid(360.0) as f32
}

fn wheel_angle(z: f32, steering: f32) -> f32 {
    if z > 0.0 {
        // Positive strafe is A (left). At yaw zero the front is +Z; +Y rotation
        // points it toward +X, which is left (east) when facing south in Horizon.
        steering * STEER_ANGLE
    } else {
        0.0
    }
}

fn circle(radius: f32, segment: usize) -> [f32; 2] {
    let angle = segment as f32 * std::f32::consts::TAU / WHEEL_SEGMENTS as f32;
    let (sin, cos) = angle.sin_cos();
    [radius * cos, radius * sin]
}

fn wheel_point(x: f32, radius: f32, segment: usize) -> [f32; 3] {
    let [y, z] = circle(radius, segment);
    [x, y, z]
}

fn wheel_face(
    draw: &mut dyn BlockEntityDrawContext,
    x: f32,
    inner: f32,
    outer: f32,
    segment: usize,
    color: u32,
) {
    let a = wheel_point(x, inner, segment);
    let b = wheel_point(x, outer, segment);
    let c = wheel_point(x, outer, (segment + 1) % WHEEL_SEGMENTS);
    let d = wheel_point(x, inner, (segment + 1) % WHEEL_SEGMENTS);
    if x > 0.0 {
        quad(draw, [a, b, c, d], color);
    } else {
        quad(draw, [d, c, b, a], color);
    }
}

fn wheel(draw: &mut dyn BlockEntityDrawContext, x: f32, z: f32, turn: f32, spin: f32) {
    draw.push();
    draw.translate([x, WHEEL_Y, z]);
    draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], spin, [0.0; 3]);
    for segment in 0..WHEEL_SEGMENTS {
        let next = (segment + 1) % WHEEL_SEGMENTS;
        let left = wheel_point(-WHEEL_WIDTH, WHEEL_RADIUS, segment);
        let left_next = wheel_point(-WHEEL_WIDTH, WHEEL_RADIUS, next);
        let right = wheel_point(WHEEL_WIDTH, WHEEL_RADIUS, segment);
        let right_next = wheel_point(WHEEL_WIDTH, WHEEL_RADIUS, next);
        quad(
            draw,
            [left, left_next, right_next, right],
            if segment % 4 == 0 { TREAD } else { TIRE },
        );
        // Two caps and two rim rings make the tires round and visible from either side.
        for x in [-WHEEL_WIDTH, WHEEL_WIDTH] {
            wheel_face(draw, x, 0.0, WHEEL_RADIUS, segment, TIRE);
            wheel_face(draw, x * 1.01, 0.17, 0.24, segment, RIM);
        }
    }
    // The cross and center rotate with the tire: spin remains visible even on a plain wheel.
    box_at(draw, [-0.16, -0.025, -0.145], [0.16, 0.025, 0.145], HUB);
    box_at(draw, [-0.16, -0.145, -0.025], [0.16, 0.145, 0.025], HUB);
    box_at(draw, [-0.175, -0.065, -0.065], [0.175, 0.065, 0.065], HUB);
    draw.pop();
}

fn body(draw: &mut dyn BlockEntityDrawContext) {
    // The model faces south (+Z) at yaw zero. The yellow headlights are at +Z, the plate at -Z.
    box_at(draw, [-0.78, 0.29, -1.12], [0.78, 0.50, 1.12], TRIM);
    box_at(draw, [-0.82, 0.35, -1.20], [0.82, 0.64, 1.20], BODY);
    box_at(draw, [-0.74, 0.64, 0.62], [0.74, 0.78, 1.12], BODY);
    box_at(draw, [-0.74, 0.64, -1.10], [0.74, 0.77, -0.62], BODY);
    box_at(draw, [-0.72, 0.64, -0.63], [0.72, 0.80, 0.65], BODY_DARK);
    mirrored(draw, [-0.85, 0.40, -0.89], [-0.73, 0.55, 0.89], BODY_DARK);
    mirrored(draw, [-0.86, 0.57, -1.04], [-0.75, 0.66, -0.50], BODY);
    mirrored(draw, [-0.86, 0.57, 0.50], [-0.75, 0.66, 1.04], BODY);

    // Separate glass panels and pillars: the cabin has a real outline, not a solid cube.
    box_at(draw, [-0.60, 0.81, 0.43], [0.60, 1.22, 0.48], WINDOW);
    box_at(draw, [-0.60, 0.81, -0.48], [0.60, 1.22, -0.43], WINDOW);
    mirrored(draw, [-0.65, 0.81, -0.40], [-0.60, 1.22, -0.05], WINDOW);
    mirrored(draw, [-0.65, 0.81, 0.05], [-0.60, 1.22, 0.40], WINDOW);
    box_at(draw, [-0.68, 1.23, -0.48], [0.68, 1.31, 0.48], BODY);
    mirrored(draw, [-0.70, 0.78, -0.49], [-0.61, 1.24, -0.40], BODY);
    mirrored(draw, [-0.70, 0.78, 0.40], [-0.61, 1.24, 0.49], BODY);
    mirrored(draw, [-0.69, 0.78, -0.05], [-0.61, 1.24, 0.05], BODY);
    mirrored(draw, [-0.89, 0.89, 0.31], [-0.71, 0.97, 0.45], TRIM);
    mirrored(draw, [-0.84, 0.67, -0.16], [-0.82, 0.71, -0.02], TRIM);

    box_at(draw, [-0.78, 0.34, 1.18], [0.78, 0.43, 1.24], TRIM);
    box_at(draw, [-0.78, 0.34, -1.24], [0.78, 0.43, -1.18], TRIM);
    box_at(draw, [-0.25, 0.44, 1.20], [0.25, 0.57, 1.25], TRIM);
    box_at(draw, [-0.26, 0.43, -1.25], [0.26, 0.56, -1.20], PLATE);
    draw.unlit(true);
    mirrored(draw, [-0.64, 0.60, 1.13], [-0.32, 0.74, 1.25], HEADLIGHT);
    mirrored(draw, [-0.63, 0.58, -1.25], [-0.32, 0.70, -1.13], TAIL);
    draw.unlit(false);
}

impl EntityRenderer for Car {
    fn submit(
        &self,
        state: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let speed = double_value(state, SPEED);
        let distance = double_value(state, DISTANCE);
        let steer = steering(state);
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], -state.yaw, [0.0; 3]);
        body(draw);
        let spin = wheel_spin(distance, speed, state.partial);
        for (x, z) in [
            (-WHEEL_X, -WHEEL_Z),
            (WHEEL_X, -WHEEL_Z),
            (-WHEEL_X, WHEEL_Z),
            (WHEEL_X, WHEEL_Z),
        ] {
            wheel(draw, x, z, wheel_angle(z, steer), spin);
        }
        draw.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct Pose {
        position: [f32; 3],
        rotations: Vec<([f32; 3], f32)>,
    }

    #[derive(Debug)]
    struct Call {
        position: [f32; 3],
        rotations: Vec<([f32; 3], f32)>,
        sprite: String,
        uv: [f32; 4],
        tint: u32,
        kind: &'static str,
        bounds: Option<([f32; 3], [f32; 3])>,
    }

    #[derive(Default)]
    struct Draw {
        stack: Vec<Pose>,
        calls: Vec<Call>,
        unlit: Vec<bool>,
        missing: bool,
    }

    impl Draw {
        fn pose(&self) -> Pose {
            self.stack.last().cloned().unwrap_or(Pose {
                position: [0.0; 3],
                rotations: Vec::new(),
            })
        }
        fn record(
            &mut self,
            sprite: &str,
            uv: [f32; 4],
            tint: u32,
            kind: &'static str,
            bounds: Option<([f32; 3], [f32; 3])>,
        ) -> bool {
            if self.missing && sprite == SOLID {
                return false;
            }
            let pose = self.pose();
            self.calls.push(Call {
                position: pose.position,
                rotations: pose.rotations,
                sprite: sprite.to_owned(),
                uv,
                tint,
                kind,
                bounds,
            });
            true
        }
    }

    impl BlockEntityDrawContext for Draw {
        fn push(&mut self) {
            self.stack.push(self.pose());
        }
        fn pop(&mut self) {
            self.stack.pop();
        }
        fn translate(&mut self, by: [f32; 3]) {
            let mut pose = self.pose();
            for (value, by) in pose.position.iter_mut().zip(by) {
                *value += by;
            }
            if self.stack.is_empty() {
                self.stack.push(pose);
            } else {
                *self.stack.last_mut().unwrap() = pose;
            }
        }
        fn rotate_about(&mut self, axis: [f32; 3], degrees: f32, _pivot: [f32; 3]) {
            let mut pose = self.pose();
            pose.rotations.push((axis, degrees));
            if self.stack.is_empty() {
                self.stack.push(pose);
            } else {
                *self.stack.last_mut().unwrap() = pose;
            }
        }
        fn cube(
            &mut self,
            from: [f32; 3],
            to: [f32; 3],
            faces: [Option<CubeFace<'_>>; 6],
            tint: u32,
        ) -> bool {
            assert!(from.iter().zip(to).all(|(a, b)| *a < b));
            let face = faces[0].unwrap();
            assert!(
                faces
                    .iter()
                    .all(|face| face.is_some() && face.unwrap().sprite == faces[0].unwrap().sprite)
            );
            self.record(
                face.sprite,
                face.uv.unwrap(),
                tint,
                "cube",
                Some((from, to)),
            )
        }
        fn quad(&mut self, sprite: &str, corners: [[f32; 3]; 4], uv: [f32; 4], tint: u32) -> bool {
            assert!(corners.into_iter().flatten().all(f32::is_finite));
            self.record(sprite, uv, tint, "quad", None)
        }
        fn unlit(&mut self, on: bool) {
            self.unlit.push(on);
        }
    }

    fn render(speed: f64, distance: f64, steer: f32, missing: bool) -> Draw {
        let mut state: EntityRenderState = mod_api::__private::built::EntityRenderState {
            id: 1,
            partial: 0.5,
            age: 0.0,
            yaw: 45.0,
            pitch: 0.0,
            living: None,
            item: None,
            values: EntityRenderStateValues::default(),
        }
        .into();
        state.values.set(SPEED, Tag::Double(speed.to_bits()));
        state.values.set(DISTANCE, Tag::Double(distance.to_bits()));
        state.values.set(STEER, Tag::Float(steer.to_bits()));
        let mut draw = Draw {
            missing,
            ..Default::default()
        };
        Car.submit(&state, &mut draw).unwrap();
        draw
    }

    #[test]
    fn geometry_is_solid_tinted_and_has_four_wheels() {
        let draw = render(0.0, 0.0, 0.0, false);
        assert!(
            draw.calls
                .iter()
                .any(|call| call.tint == BODY && call.kind == "cube")
        );
        assert!(
            draw.calls
                .iter()
                .any(|call| call.tint == WINDOW && call.kind == "cube")
        );
        assert!(
            draw.calls
                .iter()
                .all(|call| call.sprite == SOLID && call.uv == WHITE_UV)
        );
        let mut positions = draw
            .calls
            .iter()
            .filter(|call| call.position != [0.0; 3])
            .map(|call| call.position)
            .collect::<Vec<_>>();
        positions.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[2].total_cmp(&b[2])));
        positions.dedup_by(|a, b| a == b);
        assert_eq!(
            positions,
            [
                [-WHEEL_X, WHEEL_Y, -WHEEL_Z],
                [-WHEEL_X, WHEEL_Y, WHEEL_Z],
                [WHEEL_X, WHEEL_Y, -WHEEL_Z],
                [WHEEL_X, WHEEL_Y, WHEEL_Z]
            ]
        );
        assert_eq!(draw.unlit, [true, false]);
    }

    #[test]
    fn only_front_wheels_steer_and_all_wheels_spin() {
        let draw = render(0.3, 0.25, 1.0, false);
        let calls = draw
            .calls
            .iter()
            .filter(|call| call.position != [0.0; 3])
            .collect::<Vec<_>>();
        for call in calls {
            assert_eq!(call.rotations[0], ([0.0, 1.0, 0.0], -45.0));
            assert_eq!(
                call.rotations[1],
                (
                    [0.0, 1.0, 0.0],
                    if call.position[2] > 0.0 { 28.0 } else { 0.0 }
                )
            );
            assert_eq!(call.rotations[2].0, [1.0, 0.0, 0.0]);
            assert!(call.rotations[2].1 > 0.0);
        }
        assert_eq!(wheel_angle(WHEEL_Z, -1.0), -28.0);
        assert_eq!(wheel_angle(-WHEEL_Z, -1.0), 0.0);
        assert!(
            (wheel_spin(1.0, 0.0, 0.0) - 360.0 / (2.0 * std::f32::consts::PI * WHEEL_RADIUS)).abs()
                < 0.001
        );
        assert!(
            (wheel_spin(-1.0, 0.0, 0.0) - 360.0
                + 360.0 / (2.0 * std::f32::consts::PI * WHEEL_RADIUS))
                .abs()
                < 0.001
        );
        assert_eq!(wheel_spin(f64::NAN, f64::NAN, f32::NAN), 0.0);
    }

    #[test]
    fn front_lights_and_rear_plate_make_orientation_clear() {
        let draw = render(0.0, 0.0, 0.0, false);
        let headlights = draw
            .calls
            .iter()
            .filter(|call| call.tint == HEADLIGHT)
            .collect::<Vec<_>>();
        assert_eq!(headlights.len(), 2);
        assert!(
            headlights
                .iter()
                .all(|call| call.bounds.unwrap().0[2] > 0.0)
        );
        let taillights = draw
            .calls
            .iter()
            .filter(|call| call.tint == TAIL)
            .collect::<Vec<_>>();
        assert_eq!(taillights.len(), 2);
        assert!(
            taillights
                .iter()
                .all(|call| call.bounds.unwrap().1[2] < 0.0)
        );
        assert!(
            draw.calls
                .iter()
                .filter(|call| call.tint == PLATE)
                .all(|call| call.bounds.unwrap().1[2] < 0.0)
        );
    }

    #[test]
    fn fallback_is_the_horizon_vanilla_sprite_key() {
        let draw = render(0.0, 0.0, 0.0, true);
        assert!(draw.calls.len() > 100);
        assert!(draw.calls.iter().all(|call| call.sprite == FALLBACK));
    }
}
