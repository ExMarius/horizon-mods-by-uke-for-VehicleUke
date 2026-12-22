//! VehicleUke: a native, both-side Horizon vehicle mod.
mod command;
mod model;
mod physics;
mod renderer;
mod state;
mod vehicle;

use mod_api::{
    EntityConstructingEvent, EntityInteractEvent, Flow, GeneralEntityCategory, GeneralSavePolicy,
    Hooks, HostSide, Identifier, InteractionResult, PlayerInputEvent, PlayerLeavingEvent,
    RegisterCommandsEvent, RegisterEntityRenderStateModifiersEvent, RegisterEntityRenderersEvent,
    RegisterRuntimeSpritesEvent, Registrar, RegistrationContext, RunModCommandEvent, RuntimeSprite,
    ServerHost, TextureAtlas,
};
use std::sync::Arc;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = registrar.declare_general_entity(
            "car",
            GeneralEntityCategory::Misc,
            model::COLLISION_X as f64 * 2.0,
            model::DRIVER_ATTACHMENT_Y as f64,
            GeneralSavePolicy::Save,
            true,
            8,
            1,
            1,
            &[],
        );
        registrar.entity_part(state::CAR, vehicle::Car);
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
