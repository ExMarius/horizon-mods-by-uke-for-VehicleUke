use super::super::{Game, commands::Target, general::GeneralRow};
use horizon_core::{
    geometry::Vec3,
    nbt::{Compound, Tag},
};

// This helper is injected into Horizon's patched crate, so it cannot refer to the mod's
// `model` module. Keep these seat offsets in sync with `model.rs`.
const SEAT_Z: f32 = 0.15;
const DRIVER_SEAT_Z: f32 = SEAT_Z - 0.15;
const PASSENGER_SEAT_Z: f32 = SEAT_Z - 0.05;

pub(crate) fn car<'a>(game: &'a Game<'_>, vehicle: u32) -> Option<&'a GeneralRow> {
    let row = game
        .resident_entities
        .general
        .rows
        .iter()
        .find(|row| row.id == vehicle)?;
    if super::super::general::general_type_catalog().key(row.type_slot) != "vehicleuke:car"
        || game.persist.removals.contains(&Target::General(vehicle))
        || game.remote.as_ref().is_some_and(|remote| {
            !remote
                .entities
                .get(&(vehicle as i32))
                .is_some_and(|tracked| tracked.kind == "vehicleuke:car")
        })
    {
        return None;
    }
    Some(row)
}

fn uuid(data: &Compound, key: &str) -> Option<u128> {
    let Some(Tag::IntArray(words)) = data.get(&key.into()) else {
        return None;
    };
    if words.len() != 4 {
        return None;
    }
    Some(
        words
            .iter()
            .fold(0u128, |uuid, &word| (uuid << 32) | (word as u32) as u128),
    )
}

fn state(game: &Game<'_>, vehicle: u32) -> Option<(Option<u128>, Option<u128>)> {
    let entry = if let Some(remote) = game.remote.as_ref() {
        remote
            .attachments
            .get(&horizon_mod_runtime::attachments::Holder::Entity(vehicle))?
            .entry("vehicleuke", "car")
            .ok()??
            .saved()?
    } else {
        game.entity_attachments
            .get(&vehicle)?
            .entry("vehicleuke", "car")
            .ok()??
            .saved()?
    };
    let Some(Tag::Compound(value)) = entry.get(&"value".into()) else {
        return None;
    };
    Some((uuid(value, "driver"), uuid(value, "passenger")))
}

fn rider_uuid(game: &Game<'_>, id: u32) -> Option<u128> {
    if let Some(remote) = game.remote.as_ref() {
        if remote.entity_id == id as i32 {
            return Some(remote.profile);
        }
        return remote.level_players.get(&(id as i32)).copied();
    }
    if game.lan_acting_entity == Some(id) && game.lan_acting_uuid.is_some() {
        return game.lan_acting_uuid;
    }
    if let Some(host) = game.lan.as_ref()
        && let Some(guest) = host
            .hub
            .guests
            .iter()
            .find(|guest| guest.entity_id as u32 == id)
    {
        return Some(guest.uuid);
    }
    if host_id(game) == Some(id) {
        return game
            .level
            .player_uuid
            .map(horizon_client::lan::playerdata::ints_uuid);
    }
    None
}

pub(crate) fn host_id(game: &Game<'_>) -> Option<u32> {
    if game.lan_acting.is_none() {
        return game.player.as_ref().map(|player| player.entity_id as u32);
    }
    game.lan_outer_players
        .first()
        .and_then(|outer| outer.player.as_ref())
        .map(|player| player.entity_id as u32)
}

pub(crate) fn local(game: &Game<'_>) -> Option<u32> {
    if let Some(remote) = game.remote.as_ref() {
        return Some(remote.entity_id as u32);
    }
    if game.lan_acting.is_some() {
        return game.lan_acting_entity;
    }
    game.player.as_ref().map(|player| player.entity_id as u32)
}

pub(crate) fn driver(game: &Game<'_>, vehicle: u32, id: Option<u32>) -> bool {
    let Some(id) = id else {
        return true;
    };
    if let Some((driver, passenger)) = state(game, vehicle)
        && let Some(uuid) = rider_uuid(game, id)
    {
        if driver == Some(uuid) {
            return true;
        }
        if passenger == Some(uuid) {
            return false;
        }
    }
    if let Some(remote) = game.remote.as_ref() {
        let mut riders: Vec<_> = remote
            .passenger_vehicles
            .iter()
            .filter(|(_, seat)| seat.vehicle == vehicle)
            .map(|(&id, seat)| (seat.index, id))
            .collect();
        riders.sort_unstable_by_key(|&(index, id)| (index, id));
        if let Some((index, _)) = riders
            .iter()
            .enumerate()
            .find(|&(_, &(_, rider))| rider == id)
        {
            return index == 0;
        }
        return riders.is_empty();
    }
    if let Some(host) = game.lan.as_ref() {
        let mut riders: Vec<_> = host
            .hub
            .guests
            .iter()
            .filter(|guest| game.guest_current_vehicle(guest.conn) == Some(vehicle))
            .map(|guest| (guest.vehicle_order, guest.entity_id as u32))
            .collect();
        if game.host_current_vehicle() == Some(vehicle)
            && let Some(id) = host_id(game)
            && riders.iter().all(|&(_, rider)| rider != id)
        {
            riders.push((i64::MIN, id));
        }
        riders.sort_unstable_by_key(|&(order, id)| (order, id));
        if let Some((index, _)) = riders
            .iter()
            .enumerate()
            .find(|&(_, &(_, rider))| rider == id)
        {
            return index == 0;
        }
        return riders.is_empty();
    }
    true
}

pub(crate) fn point(row: &GeneralRow, driver: bool) -> Vec3 {
    let yaw = if row.rotation[0].is_finite() {
        f64::from(row.rotation[0]).to_radians()
    } else {
        0.0
    };
    let (sin, cos) = yaw.sin_cos();
    let x = if driver { 0.44 } else { -0.44 };
    let seat_z = if driver {
        f64::from(DRIVER_SEAT_Z)
    } else {
        f64::from(PASSENGER_SEAT_Z)
    };
    let at = row.position;
    Vec3::new(
        at.x + x * cos - seat_z * sin,
        at.y + 0.75,
        at.z + x * sin + seat_z * cos,
    )
}

pub(crate) fn order(game: &Game<'_>, vehicle: u32, passengers: &mut Vec<i32>) {
    let Some((driver, passenger)) = state(game, vehicle) else {
        return;
    };
    let mut ranked: Vec<(usize, i32)> = passengers
        .iter()
        .copied()
        .map(|id| {
            let uuid = rider_uuid(game, id as u32);
            let rank = if uuid.is_some() && uuid == driver {
                0
            } else if uuid.is_some() && uuid == passenger {
                1
            } else {
                2
            };
            (rank, id)
        })
        .collect();
    ranked.sort_by_key(|&(rank, _)| rank);
    passengers.clear();
    passengers.extend(ranked.into_iter().map(|(_, id)| id));
}

pub(crate) fn remaining(game: &Game<'_>, vehicle: u32) -> Vec<i32> {
    let mut riders = Vec::new();
    if let Some(host) = game.lan.as_ref() {
        let mut guests: Vec<_> = host
            .hub
            .guests
            .iter()
            .filter(|guest| game.guest_current_vehicle(guest.conn) == Some(vehicle))
            .map(|guest| (guest.vehicle_order, guest.entity_id))
            .collect();
        guests.sort_by_key(|&(order, id)| (order, id));
        riders.extend(guests.into_iter().map(|(_, id)| id));
    }
    if game.host_current_vehicle() == Some(vehicle)
        && let Some(id) = host_id(game)
        && !riders.contains(&(id as i32))
    {
        riders.insert(0, id as i32);
    }
    if game.lan_acting.is_some()
        && game.riding == Some(vehicle)
        && let Some(id) = game.lan_acting_entity
        && !riders.contains(&(id as i32))
    {
        riders.push(id as i32);
    }
    order(game, vehicle, &mut riders);
    riders
}
