use crate::{
    bake::{self, Pass},
    model::{self, Part, STEER_ANGLE, WHEEL_RADIUS, Wheel},
    state::{CAR_STATE, CarState},
};
use mod_api::{
    AttachmentHolder, BlockEntityDrawContext, ClientHost, DynamicTextureError, EntityRef,
    EntityRenderState, EntityRenderStateModifier, EntityRenderStateValues, EntityRenderer,
    Identifier, ModelError, ModelRef, RenderTypeRef, Tag,
};
use std::sync::{Arc, Mutex};

pub struct Car;
pub struct CarStateModifier;

const SPEED: &str = "vehicleuke:speed";
const DISTANCE: &str = "vehicleuke:distance";
const STEER: &str = "vehicleuke:steering";
const PREVIOUS_STEER: &str = "vehicleuke:previous_steering";
const PEDAL: &str = "vehicleuke:pedal";
const PREVIOUS_PEDAL: &str = "vehicleuke:previous_pedal";
const MODEL: &str = "vehicleuke:model";
const SOLID: &str = "horizon/white";
const FALLBACK: &str = "block/white_wool";
const WHITE_UV: [f32; 4] = [8.0; 4];
const TINT: u32 = u32::MAX;

#[derive(Default)]
struct Baked {
    refs: Vec<Option<ModelRef>>,
}

impl Baked {
    fn get(&self, car: u8, piece: u8, pass: Pass) -> Option<ModelRef> {
        self.refs
            .get(bake::slot(car, piece, pass))
            .copied()
            .flatten()
    }

    fn ready(&self, car: u8) -> bool {
        let controls = if car == 0 {
            &[bake::STEER, bake::BRAKE, bake::THROTTLE][..]
        } else {
            &[][..]
        };
        [bake::BODY, 1, 2, 3, 4]
            .into_iter()
            .chain(controls.iter().copied())
            .all(|piece| {
                Pass::ALL
                    .into_iter()
                    .all(|pass| self.get(car, piece, pass).is_some())
            })
    }
}

static MODELS: Mutex<Option<Arc<Baked>>> = Mutex::new(None);
static TEXTURES: Mutex<Option<std::collections::HashMap<u8, (RenderTypeRef, RenderTypeRef)>>> =
    Mutex::new(None);

/// Resolves every baked car model once per resource load, as the hook requires.
pub fn resolve_models(host: &mut dyn ClientHost) {
    let assets = host.render_assets();
    let mut baked = Baked {
        refs: vec![None; bake::MAX_CARS * bake::PIECE_COUNT * bake::PASS_COUNT],
    };
    let mut any = false;
    for id in bake::standalone_ids() {
        let Some((car, piece, pass)) = bake::parse_model(&id) else {
            continue;
        };
        let Some(path) = id.strip_prefix("vehicleuke:") else {
            continue;
        };
        let Ok(identifier) = Identifier::from_parts(bake::NAMESPACE, path) else {
            continue;
        };
        if let Ok(reference) = assets.model(&identifier) {
            baked.refs[bake::slot(car, piece, pass)] = Some(reference);
            any = true;
        }
    }
    *MODELS.lock().unwrap_or_else(|error| error.into_inner()) = any.then(|| Arc::new(baked));
}

fn current_models() -> Option<Arc<Baked>> {
    #[cfg(test)]
    return Some(Arc::new(test_baked()));
    #[cfg(not(test))]
    MODELS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

#[cfg(test)]
fn test_baked() -> Baked {
    let mut baked = Baked {
        refs: vec![None; bake::MAX_CARS * bake::PIECE_COUNT * bake::PASS_COUNT],
    };
    for (car, entry) in model::catalog::CARS.iter().enumerate() {
        let pieces: &[u8] = if entry.id == 0 {
            &[
                bake::BODY,
                1,
                2,
                3,
                4,
                bake::STEER,
                bake::BRAKE,
                bake::THROTTLE,
            ]
        } else {
            &[bake::BODY, 1, 2, 3, 4]
        };
        for &piece in pieces {
            for pass in Pass::ALL {
                let slot = bake::slot(car as u8, piece, pass);
                baked.refs[slot] = Some(mod_api::__private::built::model_ref(1, slot as u32));
            }
        }
    }
    baked
}

/// Creates the fallback atlas textures for every car without complete baked models.
pub fn prepare_textures(host: &mut dyn ClientHost) {
    let models = current_models();
    let mut guard = TEXTURES.lock().unwrap_or_else(|error| error.into_inner());
    let textures = guard.get_or_insert_with(std::collections::HashMap::new);
    for car in model::catalog::CARS.iter() {
        if models.as_ref().is_some_and(|table| table.ready(car.id)) {
            continue;
        }
        if textures.contains_key(&car.id) {
            continue;
        }
        let Ok(id) = Identifier::from_parts("vehicleuke", &format!("model/{}_atlas", car.slug))
        else {
            continue;
        };
        match host.create_dynamic_texture(
            &id,
            model::catalog::ATLAS_SIZE,
            model::catalog::ATLAS_SIZE,
            car.atlas,
        ) {
            Ok(()) | Err(DynamicTextureError::NameTaken) => {}
            Err(_) => continue,
        }
        let assets = host.render_assets();
        let opaque = assets.entity_cutout(&id);
        let glass = assets.entity_translucent(&id);
        textures.insert(car.id, (opaque, glass));
    }
}

impl EntityRenderStateModifier for CarStateModifier {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        let state = host
            .attachment_query(CAR_STATE.namespace, CAR_STATE.name)
            .query(&CAR_STATE)
            .ok()
            .and_then(|query| query.get(AttachmentHolder::Entity(entity)).ok().flatten())
            .unwrap_or_else(CarState::default);
        values.set(SPEED, Tag::Double(state.motion.speed.to_bits()));
        values.set(DISTANCE, Tag::Double(state.motion.distance.to_bits()));
        values.set(STEER, Tag::Float(state.motion.steering.to_bits()));
        values.set(
            PREVIOUS_STEER,
            Tag::Float(state.previous_steering.to_bits()),
        );
        values.set(PEDAL, Tag::Float(state.pedal.to_bits()));
        values.set(PREVIOUS_PEDAL, Tag::Float(state.previous_pedal.to_bits()));
        values.set(MODEL, Tag::Byte(state.model as i8));
        Ok(())
    }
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

fn model_value(state: &EntityRenderState) -> u8 {
    state
        .values
        .get(MODEL)
        .and_then(|value| match value {
            Tag::Byte(value) if (0..=24).contains(value) => Some(*value as u8),
            _ => None,
        })
        .unwrap_or(0)
}

fn animated(state: &EntityRenderState, current: &str, previous: &str) -> f32 {
    let value = |key: &str| {
        state
            .values
            .get(key)
            .and_then(|value| match value {
                Tag::Float(bits) => Some(f32::from_bits(*bits)),
                _ => None,
            })
            .filter(|value| value.is_finite())
    };
    let current = value(current).unwrap_or(0.0).clamp(-1.0, 1.0);
    let previous = value(previous).unwrap_or(current).clamp(-1.0, 1.0);
    let partial = if state.partial.is_finite() {
        state.partial.clamp(0.0, 1.0)
    } else {
        0.0
    };
    previous + (current - previous) * partial
}

fn steering(state: &EntityRenderState) -> f32 {
    animated(state, STEER, PREVIOUS_STEER)
}

fn pedal(state: &EntityRenderState) -> f32 {
    animated(state, PEDAL, PREVIOUS_PEDAL)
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
    if z > 0.0 { steering * STEER_ANGLE } else { 0.0 }
}

fn solid(draw: &mut dyn BlockEntityDrawContext, corners: [[f32; 3]; 4], color: u32) {
    for sprite in [SOLID, FALLBACK] {
        if draw.quad(sprite, corners, WHITE_UV, color) {
            return;
        }
    }
}

fn textures(_model: u8) -> Option<(RenderTypeRef, RenderTypeRef)> {
    #[cfg(test)]
    return Some((
        mod_api::__private::built::render_type_ref(1),
        mod_api::__private::built::render_type_ref(2),
    ));
    #[cfg(not(test))]
    TEXTURES
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .as_ref()
        .and_then(|textures| textures.get(&_model).copied())
}

/// Draws one baked piece: its main, glass, glow and glow-glass models in turn.
fn draw_piece(
    draw: &mut dyn BlockEntityDrawContext,
    table: &Baked,
    car: u8,
    piece: u8,
) -> Result<(), ModelError> {
    for pass in Pass::ALL {
        let Some(reference) = table.get(car, piece, pass) else {
            continue;
        };
        if pass.unlit() {
            draw.unlit(true);
        }
        let result = draw.model(reference, TINT);
        if pass.unlit() {
            draw.unlit(false);
        }
        result?;
    }
    Ok(())
}

fn submit_baked(
    draw: &mut dyn BlockEntityDrawContext,
    table: &Baked,
    car: u8,
    model: &model::Model,
    steer: f32,
    pedal: f32,
    spin: f32,
) -> Result<(), ModelError> {
    draw.push();
    let result = (|| {
        draw_piece(draw, table, car, bake::BODY)?;
        if car == 0 {
            draw.push();
            draw.rotate_about(
                model::STEERING_AXIS,
                model::steering_wheel_angle(steer),
                model::STEERING_CENTER,
            );
            let result = draw_piece(draw, table, car, bake::STEER);
            draw.pop();
            result?;
            for (piece, throttle) in [(bake::BRAKE, false), (bake::THROTTLE, true)] {
                draw.push();
                draw.rotate_about(
                    [1.0, 0.0, 0.0],
                    model::pedal_angle(throttle, pedal),
                    model::pedal_pivot(throttle),
                );
                let result = draw_piece(draw, table, car, piece);
                draw.pop();
                result?;
            }
        }
        for (index, wheel) in model.wheels.iter().enumerate() {
            draw.push();
            draw.translate(wheel.center);
            draw.rotate_about(
                [0.0, 1.0, 0.0],
                wheel_angle(wheel.center[2], steer),
                [0.0; 3],
            );
            draw.rotate_about([1.0, 0.0, 0.0], spin, [0.0; 3]);
            let result = draw_piece(draw, table, car, 1 + index as u8);
            draw.pop();
            result?;
        }
        Ok(())
    })();
    draw.pop();
    result
}

fn part(draw: &mut dyn BlockEntityDrawContext, part: &Part) {
    let model_id = part.faces.first().map_or(0, |face| match face.material {
        model::Material::Catalog(id, _) => id,
        _ => 0,
    });
    let types = textures(model_id);
    let mut unlit = false;
    for face in &part.faces {
        let material = face.material;
        if material.unlit() != unlit {
            unlit = material.unlit();
            draw.unlit(unlit);
        }
        if let Some(reference) = face.reference {
            let uv = std::array::from_fn(|i| reference.uv(i));
            if let Some((cutout, glass)) = types {
                let kind = if material.translucent() {
                    glass
                } else {
                    cutout
                };
                if draw.textured_quad(kind, face.points, uv, material.tint()) {
                    // The source has inward-facing interior panels. The API's cutout type
                    // culls back faces, so submit their reverse as well for the open cockpit.
                    if part.double_sided && !material.translucent() {
                        let [a, b, c, d] = face.points;
                        let [ua, ub, uc, ud] = uv;
                        draw.textured_quad(kind, [d, c, b, a], [ud, uc, ub, ua], material.tint());
                    }
                    continue;
                }
            }
            // Do not turn translucent glass into an opaque fallback when texture loading fails.
            if !material.translucent() {
                solid(draw, face.points, material.fallback());
            }
            continue;
        }
        if material
            .sprite()
            .is_some_and(|sprite| draw.quad(sprite, face.points, face.uv, material.tint()))
        {
            continue;
        }
        solid(draw, face.points, material.fallback());
    }
    if unlit {
        draw.unlit(false);
    }
}

fn steering_wheel(draw: &mut dyn BlockEntityDrawContext, component: &Part, steering: f32) {
    draw.push();
    draw.rotate_about(
        model::STEERING_AXIS,
        model::steering_wheel_angle(steering),
        model::STEERING_CENTER,
    );
    part(draw, component);
    draw.pop();
}

fn pedal_part(draw: &mut dyn BlockEntityDrawContext, component: &Part, pedal: f32) {
    let throttle = component.name == "pedal_throttle";
    draw.push();
    draw.rotate_about(
        [1.0, 0.0, 0.0],
        model::pedal_angle(throttle, pedal),
        model::pedal_pivot(throttle),
    );
    part(draw, component);
    draw.pop();
}

fn wheel(draw: &mut dyn BlockEntityDrawContext, wheel: &Wheel, steer: f32, spin: f32) {
    draw.push();
    draw.translate(wheel.center);
    draw.rotate_about(
        [0.0, 1.0, 0.0],
        wheel_angle(wheel.center[2], steer),
        [0.0; 3],
    );
    draw.rotate_about([1.0, 0.0, 0.0], spin, [0.0; 3]);
    part(draw, &wheel.part);
    draw.pop();
}

/// Direct quad drawing, kept for the case where the engine did not bake the models.
fn submit_quads(
    draw: &mut dyn BlockEntityDrawContext,
    model: &model::Model,
    steer: f32,
    pedal: f32,
    spin: f32,
) {
    for component in &model.parts {
        match component.name {
            "steering_wheel" => steering_wheel(draw, component, steer),
            "pedal_brake" | "pedal_throttle" => pedal_part(draw, component, pedal),
            _ => part(draw, component),
        }
    }
    for component in &model.wheels {
        wheel(draw, component, steer, spin);
    }
}

impl EntityRenderer for Car {
    fn submit(
        &self,
        state: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let model_id = model_value(state);
        let model = model::catalog::car(model_id)
            .unwrap_or_else(|| model::catalog::car(0).expect("Huracán catalog entry"))
            .model();
        let steer = steering(state);
        let pedal = pedal(state);
        let spin = wheel_spin(
            double_value(state, DISTANCE),
            double_value(state, SPEED),
            state.partial,
        );
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], -state.yaw, [0.0; 3]);
        if let Some(table) = current_models().filter(|table| table.ready(model_id)) {
            if submit_baked(draw, &table, model_id, model, steer, pedal, spin).is_err() {
                submit_quads(draw, model, steer, pedal, spin);
            }
        } else {
            submit_quads(draw, model, steer, pedal, spin);
        }
        draw.pop();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Material;
    use mod_api::__private::game::Fields;
    use mod_api::CubeFace;

    #[derive(Clone, Debug)]
    struct Pose {
        position: [f32; 3],
        rotations: Vec<([f32; 3], f32)>,
        pivots: Vec<[f32; 3]>,
    }
    #[derive(Debug)]
    struct Call {
        position: [f32; 3],
        rotations: Vec<([f32; 3], f32)>,
        pivots: Vec<[f32; 3]>,
        sprite: String,
        uv: [[f32; 2]; 4],
        tint: u32,
        corners: [[f32; 3]; 4],
    }
    #[derive(Debug)]
    struct ModelCall {
        position: [f32; 3],
        rotations: Vec<([f32; 3], f32)>,
        pivots: Vec<[f32; 3]>,
        car: u8,
        piece: u8,
        pass: Pass,
        tint: u32,
        unlit: bool,
    }
    #[derive(Default)]
    struct Draw {
        stack: Vec<Pose>,
        calls: Vec<Call>,
        models: Vec<ModelCall>,
        unlit: Vec<bool>,
        unlit_now: bool,
        missing: bool,
        no_models: bool,
    }
    impl Draw {
        fn pose(&self) -> Pose {
            self.stack.last().cloned().unwrap_or(Pose {
                position: [0.0; 3],
                rotations: Vec::new(),
                pivots: Vec::new(),
            })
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
        fn rotate_about(&mut self, axis: [f32; 3], degrees: f32, pivot: [f32; 3]) {
            let mut pose = self.pose();
            pose.rotations.push((axis, degrees));
            pose.pivots.push(pivot);
            if self.stack.is_empty() {
                self.stack.push(pose);
            } else {
                *self.stack.last_mut().unwrap() = pose;
            }
        }
        fn cube(&mut self, _: [f32; 3], _: [f32; 3], _: [Option<CubeFace<'_>>; 6], _: u32) -> bool {
            panic!("reference parts must draw quads")
        }
        fn quad(&mut self, sprite: &str, corners: [[f32; 3]; 4], uv: [f32; 4], tint: u32) -> bool {
            if self.missing && (sprite == SOLID || sprite.starts_with("vehicleuke:")) {
                return false;
            }
            assert!(corners.into_iter().flatten().all(f32::is_finite));
            let pose = self.pose();
            self.calls.push(Call {
                position: pose.position,
                rotations: pose.rotations,
                pivots: pose.pivots,
                sprite: sprite.to_owned(),
                uv: [
                    [uv[0], uv[1]],
                    [uv[0], uv[3]],
                    [uv[2], uv[3]],
                    [uv[2], uv[1]],
                ],
                tint,
                corners,
            });
            true
        }
        fn textured_quad(
            &mut self,
            kind: RenderTypeRef,
            corners: [[f32; 3]; 4],
            uv: [[f32; 2]; 4],
            tint: u32,
        ) -> bool {
            if self.missing {
                return false;
            }
            assert!(corners.into_iter().flatten().all(f32::is_finite));
            assert!(uv.into_iter().flatten().all(|v| (0.0..=1.0).contains(&v)));
            let pose = self.pose();
            let sprite = if kind == mod_api::__private::built::render_type_ref(1) {
                "atlas:cutout"
            } else if kind == mod_api::__private::built::render_type_ref(2) {
                "atlas:glass"
            } else {
                panic!("unknown render type")
            };
            self.calls.push(Call {
                position: pose.position,
                rotations: pose.rotations,
                pivots: pose.pivots,
                sprite: sprite.to_owned(),
                uv,
                tint,
                corners,
            });
            true
        }
        fn unlit(&mut self, on: bool) {
            self.unlit.push(on);
            self.unlit_now = on;
        }
        fn model(&mut self, model: ModelRef, tint: u32) -> Result<(), ModelError> {
            if self.missing || self.no_models {
                return Err(ModelError::UnknownModel);
            }
            let slot = model.fields().slot as usize;
            let pass = Pass::ALL[slot % bake::PASS_COUNT];
            let piece = ((slot / bake::PASS_COUNT) % bake::PIECE_COUNT) as u8;
            let car = (slot / (bake::PASS_COUNT * bake::PIECE_COUNT)) as u8;
            let pose = self.pose();
            self.models.push(ModelCall {
                position: pose.position,
                rotations: pose.rotations,
                pivots: pose.pivots,
                car,
                piece,
                pass,
                tint,
                unlit: self.unlit_now,
            });
            Ok(())
        }
    }
    fn render(speed: f64, distance: f64, steer: f32, missing: bool) -> Draw {
        render_controls(speed, distance, steer, steer, 0.0, 0.0, missing)
    }

    fn render_controls(
        speed: f64,
        distance: f64,
        steer: f32,
        previous_steer: f32,
        pedal: f32,
        previous_pedal: f32,
        missing: bool,
    ) -> Draw {
        render_model(
            0,
            speed,
            distance,
            steer,
            previous_steer,
            pedal,
            previous_pedal,
            missing,
            missing,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_model(
        model: u8,
        speed: f64,
        distance: f64,
        steer: f32,
        previous_steer: f32,
        pedal: f32,
        previous_pedal: f32,
        missing: bool,
        no_models: bool,
    ) -> Draw {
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
        state
            .values
            .set(PREVIOUS_STEER, Tag::Float(previous_steer.to_bits()));
        state.values.set(PEDAL, Tag::Float(pedal.to_bits()));
        state
            .values
            .set(PREVIOUS_PEDAL, Tag::Float(previous_pedal.to_bits()));
        state.values.set(MODEL, Tag::Byte(model as i8));
        let mut draw = Draw {
            missing,
            no_models,
            ..Default::default()
        };
        Car.submit(&state, &mut draw).unwrap();
        draw
    }
    #[test]
    fn reference_geometry_and_four_center_pivots() {
        let draw = render(0.0, 0.0, 0.0, false);
        assert!(
            draw.calls.is_empty(),
            "baked models must replace per-quad calls"
        );
        assert!(draw.models.len() >= 16 && draw.models.len() < 64);
        assert!(draw.models.iter().all(|c| c.car == 0 && c.tint == TINT));
        let body = draw
            .models
            .iter()
            .filter(|c| c.piece == bake::BODY)
            .map(|c| c.pass)
            .collect::<Vec<_>>();
        for pass in Pass::ALL {
            assert!(body.contains(&pass), "missing body pass {pass:?}");
        }
        let glass = draw
            .models
            .iter()
            .find(|c| c.piece == bake::BODY && c.pass == Pass::Glass)
            .unwrap();
        assert!(!glass.unlit);
        let glow = draw
            .models
            .iter()
            .find(|c| c.piece == bake::BODY && c.pass == Pass::Glow)
            .unwrap();
        assert!(glow.unlit);
        assert!(draw.models.iter().any(|c| c.piece == bake::STEER));
        assert!(draw.models.iter().any(|c| c.piece == bake::BRAKE));
        assert!(draw.models.iter().any(|c| c.piece == bake::THROTTLE));
        let mut positions = draw
            .models
            .iter()
            .filter(|c| c.position != [0.0; 3])
            .map(|c| c.position)
            .collect::<Vec<_>>();
        positions.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[2].total_cmp(&b[2])));
        positions.dedup();
        assert_eq!(
            positions,
            [
                [
                    -model::WHEEL_CENTER_X,
                    model::WHEEL_REAR_Y,
                    model::WHEEL_REAR_Z
                ],
                [
                    -model::WHEEL_CENTER_X,
                    model::WHEEL_Y,
                    model::WHEEL_CENTER_Z
                ],
                [
                    model::WHEEL_CENTER_X,
                    model::WHEEL_REAR_Y,
                    model::WHEEL_REAR_Z
                ],
                [model::WHEEL_CENTER_X, model::WHEEL_Y, model::WHEEL_CENTER_Z]
            ]
        );
        assert!(draw.unlit.contains(&true));
        assert!(draw.unlit.contains(&false));
        // Every non-Huracán car draws its own body and four wheels.
        let catalog = render_model(5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, false, false);
        assert!(catalog.models.iter().all(|c| c.car == 5));
        let pieces = catalog
            .models
            .iter()
            .map(|c| c.piece)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(pieces.into_iter().collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
    }
    #[test]
    fn only_front_wheels_steer_and_all_spin() {
        let draw = render(0.3, 0.25, 1.0, false);
        let wheels = draw
            .models
            .iter()
            .filter(|c| (1..=4).contains(&c.piece))
            .collect::<Vec<_>>();
        assert!(wheels.len() >= 4);
        for call in wheels {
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
        assert_eq!(wheel_angle(model::WHEEL_CENTER_Z, -1.0), -28.0);
        assert_eq!(wheel_angle(model::WHEEL_REAR_Z, -1.0), 0.0);
        assert!(
            (wheel_spin(1.0, 0.0, 0.0) - 360.0 / (2.0 * std::f32::consts::PI * WHEEL_RADIUS)).abs()
                < 0.001
        );
        assert_eq!(wheel_spin(f64::NAN, f64::NAN, f32::NAN), 0.0);
    }
    #[test]
    fn wheel_and_pedals_interpolate_around_their_authored_pivots() {
        let draw = render_controls(0.0, 0.0, 1.0, 0.0, 1.0, 0.0, false);
        let wheel = draw
            .models
            .iter()
            .find(|call| {
                call.piece == bake::STEER && call.pivots.get(1) == Some(&model::STEERING_CENTER)
            })
            .unwrap();
        assert_eq!(
            wheel.rotations[1],
            (model::STEERING_AXIS, model::steering_wheel_angle(0.5))
        );
        let throttle = draw
            .models
            .iter()
            .find(|call| {
                call.piece == bake::THROTTLE
                    && call.pivots.get(1) == Some(&model::pedal_pivot(true))
            })
            .unwrap();
        assert_eq!(
            throttle.rotations[1],
            ([1.0, 0.0, 0.0], model::PEDAL_ANGLE * 0.5)
        );
        let brake = draw
            .models
            .iter()
            .find(|call| {
                call.piece == bake::BRAKE && call.pivots.get(1) == Some(&model::pedal_pivot(false))
            })
            .unwrap();
        assert_eq!(brake.rotations[1], ([1.0, 0.0, 0.0], 0.0));
        let draw = render_controls(0.0, 0.0, 0.0, 0.0, -1.0, -1.0, false);
        let brake = draw
            .models
            .iter()
            .find(|call| {
                call.piece == bake::BRAKE && call.pivots.get(1) == Some(&model::pedal_pivot(false))
            })
            .unwrap();
        assert_eq!(brake.rotations[1], ([1.0, 0.0, 0.0], model::PEDAL_ANGLE));
    }
    #[test]
    fn front_lights_rear_lights_and_plate_have_orientation() {
        let m = model::model();
        for (name, front) in [
            ("front_light_left", true),
            ("front_light_right", true),
            ("rear_light_left", false),
            ("rear_light_right", false),
            ("front_plate", true),
            ("rear_plate", false),
        ] {
            let part = m.parts.iter().find(|p| p.name == name).unwrap();
            assert!(part.faces.iter().all(|f| {
                f.points
                    .iter()
                    .all(|p| if front { p[2] > 1.0 } else { p[2] < -1.0 })
            }));
        }
    }
    #[test]
    fn missing_models_fall_back_without_losing_materials() {
        let draw = render_model(0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, false, true);
        assert!(draw.models.is_empty());
        assert!(draw.calls.len() > 20_000 && draw.calls.len() < 60_000);
        assert!(
            draw.calls
                .iter()
                .all(|c| c.sprite == "atlas:cutout" || c.sprite == "atlas:glass")
        );
        assert!(draw.calls.iter().any(|c| c.sprite == "atlas:glass"));
        assert!(
            draw.calls
                .iter()
                .any(|c| c.tint == Material::Reference(13).tint())
        );
        let draw = render_model(5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, false, true);
        assert!(draw.models.is_empty());
        assert!(draw.calls.len() > 15_000 && draw.calls.len() < 60_000);
        assert!(
            draw.calls
                .iter()
                .all(|c| c.sprite == "atlas:cutout" || c.sprite == "atlas:glass")
        );
    }
    #[test]
    fn missing_sprites_fall_back_without_losing_materials() {
        let draw = render(0.0, 0.0, 0.0, true);
        assert!(draw.models.is_empty());
        assert!(draw.calls.len() > 20_000 && draw.calls.len() < 60_000);
        assert!(draw.calls.iter().all(|c| c.sprite == FALLBACK));
        assert!(
            draw.calls
                .iter()
                .any(|c| c.tint == Material::Reference(13).fallback())
        );
        assert!(draw.calls.iter().all(|c| c.uv == [[8.0; 2]; 4]));
        assert!(!draw.calls.iter().any(|c| c.sprite == "atlas:glass"));
    }
}
