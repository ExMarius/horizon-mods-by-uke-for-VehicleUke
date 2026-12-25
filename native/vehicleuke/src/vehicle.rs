use crate::{
    physics::{Controls, step_movement},
    state::CAR_STATE,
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

pub fn car_state(host: &dyn Host, entity: EntityRef) -> Option<crate::state::CarState> {
    let batch = host.attachment_query(CAR_STATE.namespace, CAR_STATE.name);
    let query = batch.query(&CAR_STATE).ok()?;
    query
        .get(mod_api::AttachmentHolder::Entity(entity))
        .ok()
        .flatten()
}

pub fn is_car_kind(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| kind.id(host) == crate::state::CAR)
}

pub fn is_car(host: &dyn Host, entity: EntityRef) -> bool {
    car_state(host, entity).is_some()
}

pub fn owner(host: &dyn Host, entity: EntityRef) -> Option<u128> {
    car_state(host, entity)?.owner
}

pub fn client_driver(
    host: &dyn mod_api::ClientHost,
    entity: EntityRef,
    vehicle: EntityRef,
) -> bool {
    let uuid = host
        .local_player()
        .filter(|player| player.entity() == entity)
        .map(|player| player.uuid())
        .or_else(|| entity.known_uuid(host));
    if let Some(driver) =
        uuid.and_then(|uuid| car_state(host, vehicle).and_then(|state| state.role(uuid)))
    {
        return driver;
    }
    match vehicle.passengers(host) {
        Some(passengers) if !passengers.is_empty() => passengers.first() == Some(&entity),
        _ => true,
    }
}

pub fn owned(host: &dyn ServerHost, level: LevelRef, uuid: u128) -> Vec<EntityRef> {
    level
        .all_entities(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|entity| is_car(host, *entity) && owner(host, *entity) == Some(uuid))
        .collect()
}

fn player_for(host: &dyn ServerHost, uuid: u128) -> Option<PlayerRef> {
    host.player(uuid)
}

fn riders(host: &dyn ServerHost, car: EntityRef) -> Vec<u128> {
    let mut riders = Vec::new();
    if let Some(passengers) = car.passengers(host) {
        for passenger in passengers {
            if let Some(uuid) = passenger.known_uuid(host)
                && player_for(host, uuid).is_some()
                && !riders.contains(&uuid)
            {
                riders.push(uuid);
            }
        }
    }
    for player in host.players().server_players() {
        if player.entity().vehicle(host) == Some(car) && !riders.contains(&player.uuid()) {
            riders.push(player.uuid());
        }
    }
    riders
}

fn role(host: &dyn ServerHost, car: EntityRef, uuid: u128) -> Option<bool> {
    let mut state = car_state(host, car)?;
    state.reconcile(&riders(host, car));
    state.role(uuid)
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
    if role(host, vehicle, uuid) != Some(true) {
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
    if entity.is_shift_key_down(host) == Some(true) {
        return Some(if crate::pickup::pickup(host, player, car) {
            InteractionResult::SuccessServer
        } else {
            InteractionResult::Consume
        });
    }
    let mut state = car_state(host, car)?;
    let mut aboard = riders(host, car);
    state.reconcile(&aboard);
    if aboard.len() >= 2
        || car
            .passengers(host)
            .is_some_and(|passengers| passengers.len() >= 2)
    {
        let _ = player.tell(
            host,
            Text::literal("VehicleUke: mașina este plină (șofer și pasager)."),
        );
        return Some(InteractionResult::Consume);
    }
    let position = entity.position(host)?;
    let car_position = car.position(host)?;
    if crate::physics::distance_squared(position, car_position) > 16.0 {
        return Some(InteractionResult::Consume);
    }
    // Horizon's generic vehicle check rejects any occupied seat unless forced. Our two-player
    // check above remains authoritative; force only bypasses the generic single-seat guard.
    if entity.start_riding(host, car, true) {
        aboard.push(player.uuid());
        state.reconcile(&aboard);
        let _ = CAR_STATE.set(host, Holder::Entity(car.id()), state);
        let driver = aboard.first() == Some(&player.uuid());
        let line = if driver {
            "VehicleUke: W/A/S/D = condus, Space = frână, Sprint = accelerație, Shift = coborâre."
        } else {
            "VehicleUke: ai urcat ca pasager. Șoferul conduce; Shift = coborâre."
        };
        let _ = player.tell(host, Text::literal(line));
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
    step_movement(position, delta, grounded, |delta| {
        if entity.move_self(host, delta) {
            entity.position(host)
        } else {
            None
        }
    })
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
        let riders = riders(host, entity);
        let old = state.clone();
        state.reconcile(&riders);
        let input = state.driver.map_or(0, |uuid| flags(uuid, entity));
        // Even an unoccupied, stationary car must probe its support: terrain can be removed
        // beneath it, and a parked car must not remain floating above the old ground.
        let controls = Controls::from_flags(input);
        state.previous_steering = state.motion.steering;
        state.previous_pedal = state.pedal;
        state.motion.advance(controls);
        let pedal = if controls.brake {
            -1.0
        } else if controls.forward && !controls.backward {
            1.0
        } else if controls.backward {
            -0.5
        } else {
            0.0
        };
        state.pedal = crate::physics::approach(f64::from(state.pedal), pedal, 0.25) as f32;
        let delta = state.motion.displacement();
        if !entity.set_rotation(host, state.motion.yaw, 0.0) {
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
                state.motion.probe_ground(|probe| {
                    if entity.move_self(host, probe) {
                        entity
                            .position(host)
                            .map(|probed| std::array::from_fn(|i| probed[i] - after[i]))
                    } else {
                        None
                    }
                });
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
