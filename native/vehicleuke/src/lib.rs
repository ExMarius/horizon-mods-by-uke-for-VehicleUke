//! VehicleUke: a native, both-side Horizon vehicle mod.
mod bake;
mod camera;
mod command;
mod model;
mod physics;
mod pickup;
mod pose;
mod renderer;
mod state;
mod vehicle;

use mod_api::{
    BakeModelLoaderEvent, CameraPoseEvent, CameraTypeCycleEvent, ClientHost, ClientTickPostEvent,
    EntityConstructingEvent, EntityInteractEvent, Flow, GeneralEntityCategory, GeneralSavePolicy,
    Hooks, HostSide, Identifier, InteractionResult, ItemsEvent, LivingModelPosedEvent, LoopContext,
    ModelBakingCompletedEvent, PlayerInputEvent, PlayerLeavingEvent, PlayerTurnEvent,
    RegisterCommandsEvent, RegisterEntityRenderStateModifiersEvent, RegisterEntityRenderersEvent,
    RegisterModelLoadersEvent, RegisterRuntimeSpritesEvent, Registrar, RegistrationContext,
    RenderFramePostEvent, RenderFramePreEvent, RenderPlayerPostEvent, RenderPlayerPreEvent,
    RunModCommandEvent, RuntimeSprite, ServerHost, SetPlayerPoseEvent, StandaloneModelsEvent,
    TextureAtlas,
};
use std::sync::Arc;

#[derive(Default)]
struct Mod {
    riders: pose::Riders,
    local: pose::Local,
    camera: camera::Camera,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = registrar.declare_general_entity(
            "car",
            GeneralEntityCategory::Misc,
            model::COLLISION_X as f64 * 2.0,
            model::COLLISION_Y as f64,
            GeneralSavePolicy::Save,
            true,
            8,
            1,
            1,
            &[],
        );
        let _ = registrar.set_general_entity_pickable("car", true);
        registrar.entity_part(state::CAR, vehicle::Car);
        let item = registrar.item_key(state::CAR);
        registrar.item_part(item, pickup::CarItem);
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event.items.push(pickup::declaration());
    }

    fn entity_constructing(&self, host: HostSide<'_>, event: &mut EntityConstructingEvent) {
        if event.kind == state::CAR {
            if let HostSide::Server(host) = host {
                let _ = state::CAR_STATE.set(host, event.holder, state::CarState::default());
            }
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        command::register(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if command::run(host, event.source, event.command) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn player_input(&self, host: &mut dyn ServerHost, event: &mut PlayerInputEvent<'_>) {
        vehicle::input(host, event.player, event.flags);
    }

    fn player_leaving(&self, host: &mut dyn ServerHost, event: &mut PlayerLeavingEvent<'_>) {
        vehicle::leaving(host, event.player);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        self.camera.update(host, true);
        self.local.align(host, true);
    }

    fn render_frame_pre(&self, host: &mut dyn ClientHost, _: &mut RenderFramePreEvent) {
        renderer::prepare_textures(host);
        self.riders.begin_frame();
        self.camera.update(host, false);
        self.local.align(host, false);
    }

    fn render_frame_post(&self, _: &mut dyn ClientHost, _: &mut RenderFramePostEvent) {
        self.riders.begin_frame();
    }

    fn camera_type_cycle(&self, _: &mut dyn ClientHost, _: &mut CameraTypeCycleEvent<'_>) {
        self.camera.manual_perspective();
    }

    fn player_turn(&self, _: &dyn ClientHost, event: &mut PlayerTurnEvent) -> Flow {
        if !event.cancelled && self.camera.turn(event.xo, event.yo) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn camera_pose(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if let Some(pose) = self.camera.pose(host, event.partial) {
            *event.position = pose.position;
            event.yaw = pose.yaw;
            event.pitch = pose.pitch;
        }
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        if event.who.local
            && host
                .current_screen()
                .is_some_and(|screen| screen.id == "inventory")
        {
            return;
        }
        if let Some(rider) =
            pose::detect(host, event.player.id, event.who.local, event.player.partial)
        {
            rider.apply_body(
                event.pose,
                pose::slim(host, event.player_ref, event.who.local),
            );
            self.riders.mark_posed(event.player.id);
        }
    }

    #[listener(receive_cancelled)]
    fn render_player_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        let rider = if event.cancelled {
            None
        } else {
            pose::detect(host, event.player.id, event.who.local, event.player.partial)
        };
        self.riders.start(event.player.id, rider);
        Flow::Continue
    }

    fn living_model_posed(&self, _: &dyn LoopContext, event: &mut LivingModelPosedEvent<'_>) {
        self.riders.apply(event.entity.id, event.layer, event.model);
    }

    fn render_player_post(&self, _: &dyn ClientHost, event: &mut RenderPlayerPostEvent<'_>) {
        self.riders.end(event.player.id);
    }

    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind != state::CAR {
            return None;
        }
        match host {
            HostSide::Server(host) => vehicle::interact(host, event.entity, event.hand),
            HostSide::Client(_) => Some(InteractionResult::Consume),
        }
    }

    fn register_runtime_sprites(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRuntimeSpritesEvent<'_>,
    ) {
        const SPRITES: [(&str, &[u8]); 11] = [
            (
                "paint",
                include_bytes!("../assets/vehicleuke/textures/gui/car/paint.png"),
            ),
            (
                "tire",
                include_bytes!("../assets/vehicleuke/textures/gui/car/tire.png"),
            ),
            (
                "metal",
                include_bytes!("../assets/vehicleuke/textures/gui/car/metal.png"),
            ),
            (
                "upholstery",
                include_bytes!("../assets/vehicleuke/textures/gui/car/upholstery.png"),
            ),
            (
                "carpet",
                include_bytes!("../assets/vehicleuke/textures/gui/car/carpet.png"),
            ),
            (
                "dashboard",
                include_bytes!("../assets/vehicleuke/textures/gui/car/dashboard.png"),
            ),
            (
                "lamp",
                include_bytes!("../assets/vehicleuke/textures/gui/car/lamp.png"),
            ),
            (
                "plate",
                include_bytes!("../assets/vehicleuke/textures/gui/car/plate.png"),
            ),
            (
                "gauge_speed",
                include_bytes!("../assets/vehicleuke/textures/gui/car/gauge_speed.png"),
            ),
            (
                "gauge_tach",
                include_bytes!("../assets/vehicleuke/textures/gui/car/gauge_tach.png"),
            ),
            (
                "gauge_fuel",
                include_bytes!("../assets/vehicleuke/textures/gui/car/gauge_fuel.png"),
            ),
        ];
        for (name, png) in SPRITES {
            let path = format!("gui/car/{name}");
            if let Ok(id) = Identifier::from_parts("vehicleuke", &path) {
                event.sprites.push(RuntimeSprite {
                    atlas: TextureAtlas::Gui,
                    id,
                    png: png.to_vec(),
                });
            }
        }
    }

    fn register_model_loaders(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterModelLoadersEvent<'_>,
    ) {
        event.loaders.push(bake::LOADER.to_owned());
    }

    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        event.models.extend(bake::standalone_ids());
    }

    fn bake_model_loader(&self, _: &RegistrationContext, event: &mut BakeModelLoaderEvent<'_>) {
        if event.loader == bake::LOADER {
            event.quads.extend(bake::bake(event.model));
        }
    }

    fn model_baking_completed(&self, host: &mut dyn ClientHost, _: &mut ModelBakingCompletedEvent) {
        renderer::resolve_models(host);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        event
            .renderers
            .register(state::CAR.into(), Arc::new(renderer::Car));
    }

    fn register_entity_render_state_modifiers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
    ) {
        event
            .modifiers
            .register(state::CAR.into(), Arc::new(renderer::CarStateModifier));
    }
}
