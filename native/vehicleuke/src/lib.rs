//! VehicleUke: a native, both-side Horizon vehicle mod.
mod command;
mod physics;
mod renderer;
mod state;
mod vehicle;

use mod_api::{
    EntityConstructingEvent, EntityInteractEvent, Flow, GeneralEntityCategory, GeneralSavePolicy,
    Hooks, HostSide, InteractionResult, PlayerInputEvent, PlayerLeavingEvent,
    RegisterCommandsEvent, RegisterEntityRenderStateModifiersEvent, RegisterEntityRenderersEvent,
    Registrar, RegistrationContext, RunModCommandEvent, ServerHost,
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
            1.9,
            1.35,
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
            _ => None,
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
