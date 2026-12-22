use crate::{
    physics::{Controls, Motion, STEP_HEIGHT},
    state::{CAR, CAR_STATE, CarState},
};
use mod_api::{
    EntityPart, EntityRef, GeneralEntityTickEvent, Hand, Holder, Host, InteractionResult, LevelRef,
    PlayerRef, ServerHost, Text,
};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};

static INPUTS: LazyLock<Mutex<HashMap<u128, (u32, u8)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct Car;

pub fn is_car(host: &dyn Host, entity: EntityRef) -> bool {
    host.attachment_query(CAR_STATE.namespace, CAR_STATE.name)
        .query(&CAR_STATE)
        .ok()
        .and_then(|query| {
            query
                .get(mod_api::AttachmentHolder::Entity(entity))
                .ok()
                .flatten()
        })
        .is_some()
}

pub fn owner(host: &dyn Host, entity: EntityRef) -> Option<u128> {
    let batch = host.attachment_query(CAR_STATE.namespace, CAR_STATE.name);
    let query = batch.query(&CAR_STATE).ok()?;
    query
        .get(mod_api::AttachmentHolder::Entity(entity))
        .ok()
        .flatten()?
        .owner
}

pub fn owned(host: &dyn ServerHost, level: LevelRef, uuid: u128) -> Vec<EntityRef> {
    host.level_all_entities(level)
        .unwrap_or_default()
        .into_iter()
        .filter(|entity| is_car(host, *entity) && owner(host, *entity) == Some(uuid))
        .collect()
}

fn player_for(host: &dyn ServerHost, uuid: u128) -> Option<PlayerRef> {
    host.player(uuid)
}

fn flags(uuid: u128, entity: EntityRef) -> u8 {
    INPUTS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&uuid)
        .filter(|(id, _)| *id == entity.id())
        .map_or(0, |(_, flags)| *flags)
}

pub fn input(host: &mut dyn ServerHost, uuid: u128, raw: i32) {
    let Some(player) = player_for(host, uuid) else {
        return;
    };
    let entity = player.entity();
    let Some(vehicle) = entity.vehicle(host) else {
        INPUTS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(&uuid);
        return;
    };
    if !is_car(host, vehicle) {
        return;
    }
    let raw = raw as u8;
    if raw & 32 != 0 {
        if entity.stop_riding(host) {
            INPUTS
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .remove(&uuid);
        }
        return;
    }
    INPUTS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .insert(uuid, (vehicle.id(), raw));
}

pub fn leaving(host: &mut dyn ServerHost, uuid: u128) {
    INPUTS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .remove(&uuid);
    if let Some(player) = player_for(host, uuid) {
        let entity = player.entity();
        if entity
            .vehicle(host)
            .is_some_and(|vehicle| is_car(host, vehicle))
        {
            let _ = entity.stop_riding(host);
        }
    }
}

pub fn interact(host: &mut dyn ServerHost, id: i32, hand: Hand) -> Option<InteractionResult> {
    if hand != Hand::Main {
        return Some(InteractionResult::Consume);
    }
    let player = host.acting_player()?;
    let entity = player.entity();
    let car = host.entity(id as u32)?;
    if entity.vehicle(host) == Some(car) {
        return Some(if entity.stop_riding(host) {
            InteractionResult::SuccessServer
        } else {
            InteractionResult::Consume
        });
    }
    if entity.vehicle(host).is_some() {
        return Some(InteractionResult::Consume);
    }
    if car
        .passengers(host)
        .is_some_and(|passengers| !passengers.is_empty())
    {
        let _ = player.tell(host, Text::literal("VehicleUke: mașina este deja ocupată."));
        return Some(InteractionResult::Consume);
    }
    let position = entity.position(host)?;
    let car_position = car.position(host)?;
    if crate::physics::distance_squared(position, car_position) > 16.0 {
        return Some(InteractionResult::Consume);
    }
    if entity.start_riding(host, car, false) {
        let _ = player.tell(host, Text::literal("VehicleUke: W/A/S/D = condus, Space = frână, Sprint = accelerație, Shift = coborâre."));
        Some(InteractionResult::SuccessServer)
    } else {
        Some(InteractionResult::Consume)
    }
}

fn step(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    position: [f64; 3],
    delta: [f64; 3],
    grounded: bool,
) -> Option<[f64; 3]> {
    if !host.entity_move_self(entity, delta) {
        return None;
    }
    let after = entity.position(host)?;
    let horizontal = delta[0] * delta[0] + delta[2] * delta[2];
    let moved = (after[0] - position[0]).powi(2) + (after[2] - position[2]).powi(2);
    if grounded && horizontal > 1e-8 && moved + 1e-8 < horizontal && delta[1] >= -0.08 {
        let lift = [0.0, STEP_HEIGHT, 0.0];
        if host.entity_move_self(entity, lift) {
            let lifted = entity.position(host)?;
            if lifted[1] - position[1] > 0.01
                && host.entity_move_self(entity, [delta[0], 0.0, delta[2]])
            {
                let forward = entity.position(host)?;
                if (forward[0] - position[0]).powi(2) + (forward[2] - position[2]).powi(2)
                    > moved + 1e-8
                {
                    let _ = host.entity_move_self(entity, [0.0, -STEP_HEIGHT, 0.0]);
                    return entity.position(host);
                }
                let _ = host.entity_move_self(entity, [0.0, position[1] - lifted[1], 0.0]);
            }
        }
        return entity.position(host);
    }
    Some(after)
}

#[mod_api::horizon_part]
impl EntityPart for Car {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        if !is_car(host, entity) {
            return;
        }
        let holder = Holder::Entity(entity.id());
        let Ok(Some(mut state)) = CAR_STATE.get_existing(host, holder) else {
            return;
        };
        let Some(position) = entity.position(host) else {
            return;
        };
        let Some(passengers) = entity.passengers(host) else {
            return;
        };
        let driver = passengers.iter().find_map(|passenger| {
            passenger
                .known_uuid(host)
                .filter(|uuid| player_for(host, *uuid).is_some())
        });
        let input = driver.map_or(0, |uuid| flags(uuid, entity));
        if driver.is_none()
            && state.motion.speed.abs() < 0.001
            && state.motion.vertical == 0.0
            && state.motion.grounded
        {
            return;
        }
        let old = state.clone();
        state.motion.advance(Controls::from_flags(input));
        let delta = state.motion.displacement();
        if host.entity_set_rotation(entity, state.motion.yaw, 0.0) == false {
            state.motion.yaw = entity
                .rotation(host)
                .map_or(state.motion.yaw, |rotation| rotation[0]);
        }
        if let Some(after) = step(host, entity, position, delta, state.motion.grounded) {
            let actual = [
                after[0] - position[0],
                after[1] - position[1],
                after[2] - position[2],
            ];
            let radians = f64::from(state.motion.yaw).to_radians();
            let travel = -radians.sin() * actual[0] + radians.cos() * actual[2];
            state.motion.travel(travel);
            if delta[0].hypot(delta[2]) > 0.001
                && actual[0].hypot(actual[2]) < delta[0].hypot(delta[2]) * 0.75
            {
                state.motion.speed = 0.0;
            }
            state.motion.landed(delta[1], actual[1]);
            if !state.motion.grounded && delta[1] == 0.0 && actual[1] <= 0.0001 {
                let probe = [0.0, -0.08, 0.0];
                if host.entity_move_self(entity, probe) {
                    if let Some(probed) = entity.position(host) {
                        state.motion.landed(probe[1], probed[1] - after[1]);
                    }
                }
            }
        } else {
            state.motion.speed = 0.0;
        }
        let _ = entity.set_velocity(host, state.motion.displacement());
        if old != state {
            let _ = CAR_STATE.set(host, holder, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_driver_is_neutral() {
        assert_eq!(
            flags(u128::MAX, EntityRef::new(mod_api::WorldEpoch::new(1), 42)),
            0
        );
    }
}
