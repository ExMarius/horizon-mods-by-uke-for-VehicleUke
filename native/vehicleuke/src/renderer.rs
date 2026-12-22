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
const WHITE: &str = "minecraft:block/white_wool";
const BLACK: &str = "minecraft:block/black_wool";
const RED: &str = "minecraft:block/red_wool";
const GLASS: &str = "minecraft:block/light_blue_stained_glass";
const YELLOW: &str = "minecraft:block/yellow_wool";
const GRAY: &str = "minecraft:block/gray_wool";

impl EntityRenderStateModifier for CarStateModifier {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let batch = host.attachment_query(CAR_STATE.namespace, CAR_STATE.name);
        let state = batch
            .query(&CAR_STATE)
            .map_err(|e| format!("{e:?}"))?
            .get(AttachmentHolder::Entity(entity))
            .map_err(|e| format!("{e:?}"))?
            .unwrap_or_else(CarState::default);
        values.set(SPEED, Tag::Double(state.motion.speed.to_bits()));
        values.set(DISTANCE, Tag::Double(state.motion.distance.to_bits()));
        values.set(STEER, Tag::Float(state.motion.steering.to_bits()));
        Ok(())
    }
}

fn box_at(draw: &mut dyn BlockEntityDrawContext, min: [f32; 3], max: [f32; 3], sprite: &str) {
    let face = Some(CubeFace::new(sprite).with_uv([0.0, 0.0, 16.0, 16.0]));
    draw.cube(
        min.map(|value| value * 16.0),
        max.map(|value| value * 16.0),
        [face; 6],
        0xFFFFFF,
    );
}

fn wheel(draw: &mut dyn BlockEntityDrawContext, x: f32, z: f32, turn: f32, spin: f32) {
    draw.push();
    draw.translate([x, 0.27, z]);
    draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], spin, [0.0; 3]);
    box_at(draw, [-0.16, -0.27, -0.27], [0.16, 0.27, 0.27], BLACK);
    draw.push();
    draw.translate([0.0, 0.0, 0.0]);
    box_at(draw, [-0.165, -0.11, -0.11], [0.165, 0.11, 0.11], GRAY);
    draw.pop();
    draw.pop();
}

impl EntityRenderer for Car {
    fn submit(
        &self,
        state: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let speed = state
            .values
            .get(SPEED)
            .and_then(|value| match value {
                Tag::Double(bits) => Some(f64::from_bits(*bits) as f32),
                _ => None,
            })
            .unwrap_or(0.0);
        let distance = state
            .values
            .get(DISTANCE)
            .and_then(|value| match value {
                Tag::Double(bits) => Some(f64::from_bits(*bits)),
                _ => None,
            })
            .unwrap_or(0.0);
        let steering = state
            .values
            .get(STEER)
            .and_then(|value| match value {
                Tag::Float(bits) => Some(f32::from_bits(*bits)),
                _ => None,
            })
            .unwrap_or(0.0);
        draw.rotate_about([0.0, 1.0, 0.0], -state.yaw, [0.0; 3]);
        // The origin is the car's feet; the model faces south (+Z) at yaw zero.
        box_at(draw, [-0.82, 0.27, -1.2], [0.82, 0.62, 1.2], RED);
        box_at(draw, [-0.75, 0.62, -0.85], [0.75, 0.80, 0.8], RED);
        box_at(draw, [-0.68, 0.80, -0.35], [0.68, 1.28, 0.62], GLASS);
        box_at(draw, [-0.69, 1.28, -0.35], [0.69, 1.35, 0.62], RED);
        box_at(draw, [-0.70, 0.80, -0.39], [-0.60, 1.28, -0.29], RED);
        box_at(draw, [0.60, 0.80, -0.39], [0.70, 1.28, -0.29], RED);
        box_at(draw, [-0.70, 0.80, 0.54], [-0.60, 1.28, 0.64], RED);
        box_at(draw, [0.60, 0.80, 0.54], [0.70, 1.28, 0.64], RED);
        box_at(draw, [-0.62, 0.62, 1.12], [-0.29, 0.77, 1.21], YELLOW);
        box_at(draw, [0.29, 0.62, 1.12], [0.62, 0.77, 1.21], YELLOW);
        box_at(draw, [-0.63, 0.62, -1.21], [-0.28, 0.76, -1.12], RED);
        box_at(draw, [0.28, 0.62, -1.21], [0.63, 0.76, -1.12], RED);
        box_at(draw, [-0.31, 0.37, 1.17], [0.31, 0.53, 1.22], BLACK);
        box_at(draw, [-0.26, 0.37, -1.22], [0.26, 0.53, -1.17], WHITE);
        let partial_distance = if speed.abs() > 0.01 {
            f64::from(speed) * f64::from(state.partial)
        } else {
            0.0
        };
        let spin = ((distance + partial_distance) * 160.0 % 360.0) as f32;
        for (x, z) in [(-0.82, -0.78), (0.82, -0.78), (-0.82, 0.78), (0.82, 0.78)] {
            wheel(
                draw,
                x,
                z,
                if z > 0.0 { -steering * 28.0 } else { 0.0 },
                spin,
            );
        }
        Ok(())
    }
}
