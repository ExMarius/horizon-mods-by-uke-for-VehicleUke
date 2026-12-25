use crate::{command, physics, state, vehicle};
use mod_api::{
    Compound, EntityRef, Hand, Host, HostSide, Identifier, InteractionResult, Item, ItemPart,
    ItemStack, PlayerRef, ServerHost, Tag, Text, UseItemEvent, UseOnEvent,
};

const CUSTOM_DATA: &str = "minecraft:custom_data";
const DATA: &str = "VehicleUke";
const MAIN_SLOTS: u32 = 36;
const OFFHAND_SLOT: u32 = 40;

pub fn declaration() -> Item {
    let mut item = Item::new("car", "minecraft:stick");
    item.max_stack_size = Some(1);
    item.components = vec![
        (
            "minecraft:item_name".into(),
            Some(Tag::String("VehicleUke Car".into())),
        ),
        (
            "minecraft:item_model".into(),
            Some(Tag::String(state::CAR.into())),
        ),
    ];
    item
}

fn stationary(mut car: state::CarState) -> state::CarState {
    car.motion.speed = 0.0;
    car.motion.vertical = 0.0;
    car.motion.steering = 0.0;
    car.motion.grounded = false;
    car.previous_steering = 0.0;
    car.pedal = 0.0;
    car.previous_pedal = 0.0;
    car.driver = None;
    car.passenger = None;
    car
}

fn stored(car: &state::CarState) -> Option<Compound> {
    let mut data = Compound::new();
    data.insert(DATA.into(), Tag::Compound(state::encode(car).ok()?));
    let mut patch = Compound::new();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    Some(patch)
}

fn restored(stack: &ItemStack) -> Option<state::CarState> {
    let patch = stack.components()?.as_nbt();
    let Tag::Compound(data) = patch.get(&CUSTOM_DATA.into())? else {
        return None;
    };
    let Tag::Compound(car) = data.get(&DATA.into())? else {
        return None;
    };
    state::decode(car).ok().map(stationary)
}

fn item(host: &dyn Host, car: &state::CarState) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::from_parts("vehicleuke", "car").ok()?)?;
    let mut stack = ItemStack::of(key);
    stack.set_components(stored(car)?).ok()?;
    Some(stack)
}

fn slot(hand: Hand, selected: Option<usize>) -> Option<u32> {
    match hand {
        Hand::Main => selected
            .and_then(|slot| u32::try_from(slot).ok())
            .filter(|slot| *slot < 9),
        Hand::Off => Some(OFFHAND_SLOT),
    }
}

fn empty_slots(occupied: &[u32], preferred: Option<u32>) -> impl Iterator<Item = u32> + '_ {
    preferred
        .filter(|slot| *slot < MAIN_SLOTS)
        .into_iter()
        .chain((0..MAIN_SLOTS).filter(move |slot| Some(*slot) != preferred))
        .filter(move |slot| !occupied.contains(slot))
}

fn notify(host: &mut dyn ServerHost, player: PlayerRef, line: &str) {
    let _ = player.tell(host, Text::literal(line.to_owned()));
}

pub fn pickup(host: &mut dyn ServerHost, player: PlayerRef, car: EntityRef) -> bool {
    if !vehicle::is_car_kind(host, car) && !vehicle::is_car(host, car) {
        return false;
    }
    if car.is_vehicle(host) != Some(false) {
        notify(host, player, "VehicleUke: mașina este ocupată.");
        return false;
    }
    let mut state = vehicle::car_state(host, car).unwrap_or_default();
    if state.owner.is_some_and(|owner| owner != player.uuid()) {
        notify(
            host,
            player,
            "VehicleUke: doar proprietarul poate ridica mașina.",
        );
        return false;
    }
    let Some(position) = player.entity().position(host) else {
        return false;
    };
    let Some(car_position) = car.position(host) else {
        return false;
    };
    if physics::distance_squared(position, car_position) > 16.0 {
        notify(
            host,
            player,
            "VehicleUke: apropie-te de mașină (maximum 4 blocuri).",
        );
        return false;
    }
    if let Some([yaw, _]) = car
        .rotation(host)
        .filter(|rotation| rotation[0].is_finite())
    {
        state.motion.yaw = physics::wrap_yaw(f64::from(yaw));
    }
    let Some(stack) = item(host, &stationary(state)) else {
        return false;
    };
    let Some(inventory) = player.inventory_slots(host) else {
        return false;
    };
    let occupied: Vec<u32> = inventory.iter().map(|(slot, _)| *slot).collect();
    let selected = player
        .selected_slot(host)
        .and_then(|slot| u32::try_from(slot).ok());
    for slot in empty_slots(&occupied, selected) {
        if player
            .set_inventory_slot(host, slot, Some(stack.clone()))
            .is_err()
        {
            continue;
        }
        if car.discard(host) {
            notify(
                host,
                player,
                "VehicleUke: mașina a fost ridicată. Click dreapta cu obiectul pentru a o așeza.",
            );
            return true;
        }
        let _ = player.set_inventory_slot(host, slot, None);
        return false;
    }
    notify(
        host,
        player,
        "VehicleUke: inventarul este plin; eliberează un slot pentru mașină.",
    );
    false
}

pub struct CarItem;

fn use_car(
    host: HostSide<'_>,
    stack: &ItemStack,
    hand: Hand,
    uuid: u128,
) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return Some(InteractionResult::Success);
    };
    let Some(player) = host.player(uuid) else {
        return Some(InteractionResult::Consume);
    };
    let Some(slot) = slot(hand, player.selected_slot(host)) else {
        return Some(InteractionResult::Consume);
    };
    let Some(held) = player.inventory_slots(host).and_then(|inventory| {
        inventory
            .into_iter()
            .find_map(|(id, held)| (id == slot).then_some(held))
    }) else {
        return Some(InteractionResult::Consume);
    };
    if held != *stack {
        return Some(InteractionResult::Consume);
    }
    let Some(position) = player.entity().position(host) else {
        return Some(InteractionResult::Consume);
    };
    let Some([yaw, _]) = player
        .entity()
        .rotation(host)
        .filter(|rotation| rotation[0].is_finite())
    else {
        return Some(InteractionResult::Consume);
    };
    let mut state = restored(stack).unwrap_or_else(|| state::CarState {
        owner: None,
        motion: physics::Motion {
            yaw: physics::wrap_yaw(f64::from(yaw)),
            ..Default::default()
        },
        ..Default::default()
    });
    state.owner = Some(player.uuid());
    let Some(car) = command::spawn_state(host, player, position, yaw, state) else {
        notify(
            host,
            player,
            "VehicleUke: nu am putut așeza mașina aici. Alege un loc liber și un chunk încărcat.",
        );
        return Some(InteractionResult::Consume);
    };
    let remainder = if held.count() > 1 {
        let mut remaining = held;
        if remaining.set_count(remaining.count() - 1).is_err() {
            let _ = car.discard(host);
            return Some(InteractionResult::Consume);
        }
        Some(remaining)
    } else {
        None
    };
    if player.set_inventory_slot(host, slot, remainder).is_err() {
        let _ = car.discard(host);
        return Some(InteractionResult::Consume);
    }
    notify(
        host,
        player,
        "VehicleUke: mașina a fost așezată. Click dreapta pentru a urca.",
    );
    Some(InteractionResult::SuccessServer)
}

#[mod_api::horizon_part]
impl ItemPart for CarItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        use_car(host, event.stack, event.hand, event.player)
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        use_car(host, event.stack, event.hand, event.player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slots_prefer_the_hotbar_and_never_repeat_or_overwrite() {
        assert_eq!(
            empty_slots(&[0, 2, 40], Some(2)).collect::<Vec<_>>(),
            (1..MAIN_SLOTS)
                .filter(|slot| *slot != 2)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            empty_slots(&[], Some(5)).take(3).collect::<Vec<_>>(),
            [5, 0, 1]
        );
        assert_eq!(
            empty_slots(&(0..MAIN_SLOTS).collect::<Vec<_>>(), Some(0)).next(),
            None
        );
    }

    #[test]
    fn hand_slots_are_bounded_and_offhand_is_separate() {
        assert_eq!(slot(Hand::Main, Some(4)), Some(4));
        assert_eq!(slot(Hand::Main, Some(9)), None);
        assert_eq!(slot(Hand::Main, None), None);
        assert_eq!(slot(Hand::Off, None), Some(40));
    }

    #[test]
    fn car_item_components_round_trip_and_missing_state_is_rejected() {
        use mod_api::testing::{FakeHost, with_parts_scope};

        with_parts_scope(|| {
            let mut host = FakeHost::new();
            host.registries
                .resolve_items([Identifier::parse(state::CAR).unwrap()])
                .unwrap();
            let car = state::CarState {
                owner: Some(42),
                driver: None,
                passenger: None,
                model: 0,
                motion: physics::Motion {
                    speed: 0.4,
                    vertical: -0.08,
                    yaw: 123.0,
                    steering: 0.5,
                    grounded: true,
                    distance: 100.0,
                },
                previous_steering: 0.25,
                pedal: 1.0,
                previous_pedal: 0.75,
            };
            let stack = item(&host, &car).unwrap();
            assert_eq!(stack.count(), 1);
            assert_eq!(restored(&stack), Some(stationary(car)));
            assert!(restored(&ItemStack::of(stack.item())).is_none());
            let item = declaration();
            assert_eq!(item.id, "car");
            assert_eq!(item.template, "minecraft:stick");
            assert_eq!(item.max_stack_size, Some(1));
            assert_eq!(item.components.len(), 2);
        });
    }

    #[test]
    fn pickup_resets_motion_but_keeps_owner_orientation_and_distance() {
        let car = state::CarState {
            owner: Some(42),
            driver: None,
            passenger: None,
            model: 0,
            motion: physics::Motion {
                speed: 0.4,
                vertical: -0.08,
                yaw: 123.0,
                steering: 0.5,
                grounded: true,
                distance: 100.0,
            },
            previous_steering: 0.25,
            pedal: 1.0,
            previous_pedal: 0.75,
        };
        let car = stationary(car);
        assert_eq!(car.owner, Some(42));
        assert_eq!(car.motion.yaw, 123.0);
        assert_eq!(car.motion.distance, 100.0);
        assert_eq!(
            (
                car.motion.speed,
                car.motion.vertical,
                car.motion.steering,
                car.motion.grounded
            ),
            (0.0, 0.0, 0.0, false)
        );
        assert_eq!(state::decode(&state::encode(&car).unwrap()).unwrap(), car);
    }
}
