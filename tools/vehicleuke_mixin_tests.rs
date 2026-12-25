//! Standalone regression tests for VehicleUke's dismount and remote-rider mixins.
//! The launcher's patched game is a separate rustc crate: cargo test for the mod does not compile
//! helpers. This harness reproduces mutable callbacks and the borrowed resident rows without SDK downloads.
extern crate self as horizon_client;
extern crate self as horizon_core;
extern crate self as horizon_mod_runtime;
extern crate self as horizon_protocol;

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    marker::PhantomData,
    ops::ControlFlow,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

pub mod geometry {
    pub use crate::Vec3;
}

pub mod nbt {
    use std::collections::HashMap;
    #[derive(Clone, Debug, PartialEq)]
    pub enum Tag {
        IntArray(Vec<i32>),
        Compound(Compound),
    }
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Compound(pub HashMap<String, Tag>);
    impl Compound {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn get(&self, key: &String) -> Option<&Tag> {
            self.0.get(key)
        }
        pub fn insert(&mut self, key: String, value: Tag) {
            self.0.insert(key, value);
        }
    }
}

pub mod attachments {
    use crate::nbt::Compound;
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum Holder {
        Entity(u32),
    }
    #[derive(Clone, Debug, Default)]
    pub struct Attachments {
        entry: Option<AttachmentEntry>,
    }
    #[derive(Clone, Debug)]
    pub struct AttachmentEntry(pub Compound);
    impl AttachmentEntry {
        pub fn saved(&self) -> Option<Compound> {
            Some(self.0.clone())
        }
    }
    impl Attachments {
        pub fn entry(&self, namespace: &str, name: &str) -> Result<Option<&AttachmentEntry>, ()> {
            assert_eq!((namespace, name), ("vehicleuke", "car"));
            Ok(self.entry.as_ref())
        }
        pub fn set(&mut self, value: Compound) {
            self.entry = Some(AttachmentEntry(value));
        }
    }
}

pub mod lan {
    pub mod playerdata {
        pub fn ints_uuid(value: [i32; 4]) -> u128 {
            value
                .into_iter()
                .fold(0u128, |uuid, word| (uuid << 32) | (word as u32) as u128)
        }
    }
    pub mod entity {
        use std::collections::HashMap;
        #[derive(Default)]
        pub struct Riding {
            pub passengers: HashMap<i32, Vec<i32>>,
            pub vehicle: HashMap<i32, i32>,
        }
        impl Riding {
            pub fn add(&mut self, vehicle: i32, rider: i32) {
                self.passengers.entry(vehicle).or_default().push(rider);
                self.vehicle.insert(rider, vehicle);
            }
        }
    }
}

pub mod packets {
    pub mod play {
        #[derive(Clone, Debug, PartialEq)]
        pub struct SetPassengers {
            pub vehicle: i32,
            pub passengers: Vec<i32>,
        }
        #[derive(Clone, Debug, PartialEq)]
        pub enum Clientbound {
            SetPassengers(SetPassengers),
        }
    }
}

mod general {
    pub(crate) use crate::Row as GeneralRow;
    pub struct Catalog;

    impl Catalog {
        pub fn key(&self, slot: usize) -> &'static str {
            match slot {
                1 => "vehicleuke:car",
                _ => "minecraft:other",
            }
        }
    }

    pub fn general_type_catalog() -> Catalog {
        Catalog
    }
}

mod game {
    pub(crate) use crate::{Game, commands, general};
    pub(crate) mod seats {
        pub(crate) mod vehicleuke_roles {
            include!("../native/vehicleuke/src/mixins/roles.rs");
        }
    }
}

mod passengers {
    pub type Riders = std::collections::HashMap<u32, Vec<usize>>;
}

mod commands {
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Target {
        General(u32),
    }
}

struct Row {
    id: u32,
    type_slot: usize,
    position: Vec3,
    previous: Vec3,
    rotation: [f32; 2],
    previous_rotation: [f32; 2],
}

impl Row {
    fn effective_dimensions(&self) -> (f32, f32) {
        (2.76, 1.65)
    }
}

#[derive(Default)]
struct General {
    rows: Vec<Row>,
    callbacks: usize,
}

#[derive(Default)]
struct Resident {
    general: General,
}

#[derive(Default)]
struct Persist {
    removals: HashSet<commands::Target>,
}

#[derive(Clone)]
struct Player {
    entity_id: i32,
    position: Vec3,
    velocity: Vec3,
    fall_distance: f64,
}

#[derive(Default)]
struct Remote {
    entity_id: i32,
    profile: u128,
    level_players: HashMap<i32, u128>,
    passenger_vehicles: HashMap<u32, PassengerSeat>,
    entities: HashMap<i32, Tracked>,
    attachments: HashMap<attachments::Holder, attachments::Attachments>,
}

#[derive(Clone, Copy)]
struct PassengerSeat {
    vehicle: u32,
    index: usize,
}

struct Tracked {
    kind: &'static str,
}

struct Guest {
    conn: u32,
    uuid: u128,
    entity_id: i32,
    vehicle: Option<u32>,
    vehicle_order: i64,
    position: [f64; 3],
    previous_position: [f64; 3],
    vehicle_good: Option<[f64; 3]>,
    on_ground: bool,
    packets: RefCell<Vec<packets::play::Clientbound>>,
}
impl Guest {
    fn send(&self, packet: &packets::play::Clientbound) {
        self.packets.borrow_mut().push(packet.clone());
    }
}

#[derive(Default)]
struct Guests(Vec<Guest>);
impl Guests {
    fn iter(&self) -> std::slice::Iter<'_, Guest> {
        self.0.iter()
    }
    fn update(&mut self, index: usize, f: impl FnOnce(&mut Guest)) {
        f(&mut self.0[index]);
    }
    fn push(&mut self, guest: Guest) {
        self.0.push(guest);
    }
}
impl std::ops::Index<usize> for Guests {
    type Output = Guest;
    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}
impl std::ops::IndexMut<usize> for Guests {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}
#[derive(Default)]
struct Hub {
    guests: Guests,
}
#[derive(Default)]
struct Lan {
    hub: Hub,
}
#[derive(Default)]
struct Level {
    player_uuid: Option<[i32; 4]>,
}
struct Outer {
    player: Option<Player>,
}

#[derive(Default)]
struct World {
    light: HashMap<[i32; 3], u8>,
}

impl World {
    fn light(&self, x: i32, y: i32, z: i32) -> u8 {
        self.light.get(&[x, y, z]).copied().unwrap_or(0)
    }
}

struct EntityRenderState {
    id: u32,
}

struct Seat {
    position: Vec3,
    height: f64,
    width: f32,
}

mod glam {
    pub use crate::Vec3 as DVec3;
}

#[derive(Clone, Default)]
struct Extra {
    mount: Option<u32>,
    passenger: bool,
    vehicle_body: Option<(u32, f32, f32)>,
}

#[derive(Clone)]
struct Mob {
    id: u32,
    extra: Extra,
    body_yaw: f32,
    previous_body_yaw: f32,
    head_yaw: f32,
    position: Vec3,
    previous: Vec3,
    velocity: Vec3,
    fall_distance: f64,
    on_ground: bool,
    removed: bool,
}
impl Mob {
    fn alive(&self) -> bool {
        !self.removed
    }
}

struct Game<'a> {
    riding: Option<u32>,
    resident_entities: Resident,
    persist: Persist,
    player: Option<Player>,
    remote: Option<Remote>,
    mobs: Vec<Mob>,
    world: World,
    previous_position: Vec3,
    allowed: bool,
    leave_calls: usize,
    lan: Option<Lan>,
    lan_acting: Option<u32>,
    lan_acting_entity: Option<u32>,
    lan_acting_uuid: Option<u128>,
    lan_guest_swaps: Vec<u32>,
    lan_outer_players: Vec<Outer>,
    lan_outer_ridings: Vec<Option<u32>>,
    level: Level,
    entity_attachments: HashMap<u32, attachments::Attachments>,
    lifetime: PhantomData<&'a ()>,
}

impl Game<'_> {
    fn native_may_leave(&mut self, id: u32) -> bool {
        assert_eq!(self.riding, Some(id));
        self.leave_calls += 1;
        // The real hook can mutate the whole game, including the resident store.
        self.resident_entities.general.callbacks += 1;
        self.allowed
    }

    fn host_current_vehicle(&self) -> Option<u32> {
        if self.lan_acting.is_some() {
            self.lan_outer_ridings.first().copied().flatten()
        } else {
            self.riding
        }
    }

    fn guest_current_vehicle(&self, conn: u32) -> Option<u32> {
        if let Some(pos) = self.lan_guest_swaps.iter().position(|&c| c == conn) {
            if pos + 1 < self.lan_outer_ridings.len() {
                return self.lan_outer_ridings[pos + 1];
            } else if self.lan_acting == Some(conn) {
                return self.riding;
            }
        }
        self.lan
            .as_ref()?
            .hub
            .guests
            .iter()
            .find(|guest| guest.conn == conn)?
            .vehicle
    }

    fn boarding_order(&self, vehicle: u32, id: u32, _: bool) -> i64 {
        self.lan.as_ref().map_or(0, |host| {
            host.hub
                .guests
                .iter()
                .filter(|guest| guest.entity_id as u32 != id && guest.vehicle == Some(vehicle))
                .count() as i64
        })
    }

    fn tick_remote_entities_body(&mut self) {
        for mob in &mut self.mobs {
            mob.body_yaw = 12.0; // Stock remote_player_head_turn ran inside the entity tick.
        }
    }

    fn tick_remote_entities(&mut self) {
        self.tick_remote_entities_body();
        remote_rider::run(self);
    }

    fn position_riders(&mut self) {
        // Reproduce the stock generic pass: it uses the local passenger point for every mob.
        for mob in &mut self.mobs {
            if mob.extra.mount == Some(7) {
                mob.position = Vec3::new(10.0, 64.15, -3.0);
                mob.previous = mob.position;
            }
        }
        remote_rider::run(self);
    }
}

mod dismount {
    use super::{Game, Vec3};
    include!("../native/vehicleuke/src/mixins/seat_dismount.rs");

    pub(super) fn run(game: &mut Game<'_>) -> std::ops::ControlFlow<()> {
        car_dismount(game)
    }
}

mod remote_rider {
    use super::{Game, Vec3};
    include!("../native/vehicleuke/src/mixins/remote_rider.rs");

    pub(super) fn run(game: &mut Game<'_>) {
        remote_rider((), game);
    }
}

mod render_light {
    use super::{EntityRenderState, Game};
    include!("../native/vehicleuke/src/mixins/render_light.rs");

    pub(super) fn run(
        light: u32,
        game: &Game<'_>,
        entity: &EntityRenderState,
        block: [i32; 3],
    ) -> u32 {
        car_light(light, game, entity, block)
    }
}

mod seat_row {
    use super::{Game, Seat, Vec3};
    include!("../native/vehicleuke/src/mixins/seat_row.rs");

    pub(super) fn run(game: &Game<'_>, id: u32) -> std::ops::ControlFlow<Option<Seat>> {
        car_seat(game, id)
    }
}

mod seat {
    use super::{Game, glam};
    include!("../native/vehicleuke/src/mixins/seat.rs");

    pub(super) fn run(
        game: &Game<'_>,
        id: u32,
        me: Option<u32>,
    ) -> std::ops::ControlFlow<Option<glam::DVec3>> {
        seat(game, id, me)
    }
}

mod capacity {
    use super::Game;
    include!("../native/vehicleuke/src/mixins/capacity.rs");
    pub fn run(game: &Game<'_>, vehicle: u32) -> std::ops::ControlFlow<usize> {
        car_capacity(game, vehicle)
    }
}
mod guest_boarded {
    use super::Game;
    include!("../native/vehicleuke/src/mixins/guest_boarded.rs");
    pub fn run(game: &mut Game<'_>, conn: u32, before: Option<u32>) -> std::ops::ControlFlow<()> {
        car_guest_boarded(game, conn, before)
    }
}
mod guest_leave {
    use super::Game;
    include!("../native/vehicleuke/src/mixins/guest_leave.rs");
    pub fn run(game: &Game<'_>, vehicle: u32) -> std::ops::ControlFlow<()> {
        car_guest_leave(game, vehicle)
    }
}
mod lan_riding {
    use super::{Game, lan::entity::Riding};
    include!("../native/vehicleuke/src/mixins/lan_riding.rs");
    pub fn run(game: &Game<'_>, riding: &mut Riding) {
        car_lan_riding((), game, riding);
    }
}
mod static_riders {
    use super::{Game, Vec3, passengers};
    include!("../native/vehicleuke/src/mixins/static_riders.rs");
    pub fn run(game: &mut Game<'_>, riding: &passengers::Riders) {
        car_static_riders((), game, riding);
    }
}

fn row(id: u32, slot: usize, position: Vec3) -> Row {
    Row {
        id,
        type_slot: slot,
        position,
        previous: position,
        rotation: [0.0, 0.0],
        previous_rotation: [0.0, 0.0],
    }
}

fn game() -> Game<'static> {
    Game {
        riding: Some(7),
        resident_entities: Resident {
            general: General {
                rows: vec![
                    row(2, 1, Vec3::new(-20.0, 10.0, 5.0)),
                    row(7, 1, Vec3::new(10.0, 64.0, -3.0)),
                ],
                callbacks: 0,
            },
        },
        persist: Persist::default(),
        player: Some(Player {
            entity_id: 41,
            position: Vec3::new(1.0, 2.0, 3.0),
            velocity: Vec3::new(4.0, 5.0, 6.0),
            fall_distance: 8.0,
        }),
        remote: None,
        mobs: Vec::new(),
        world: World::default(),
        previous_position: Vec3::ZERO,
        allowed: true,
        leave_calls: 0,
        lan: None,
        lan_acting: None,
        lan_acting_entity: None,
        lan_acting_uuid: None,
        lan_guest_swaps: Vec::new(),
        lan_outer_players: Vec::new(),
        lan_outer_ridings: Vec::new(),
        level: Level {
            player_uuid: Some([0, 0, 0, 41]),
        },
        entity_attachments: HashMap::new(),
        lifetime: PhantomData,
    }
}

#[test]
fn dismounts_car_after_mutable_callback_and_resets_player() {
    let mut game = game();
    assert!(matches!(dismount::run(&mut game), ControlFlow::Break(())));
    let player = game.player.as_ref().unwrap();
    assert_eq!(game.riding, None);
    assert_eq!(game.leave_calls, 1);
    assert_eq!(game.resident_entities.general.callbacks, 1);
    assert_eq!(game.previous_position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(player.position, Vec3::new(10.0, 65.65, -3.0));
    assert_eq!(player.velocity, Vec3::ZERO);
    assert_eq!(player.fall_distance, 0.0);
}

#[test]
fn canceled_dismount_preserves_the_rider_and_player() {
    let mut game = game();
    game.allowed = false;
    assert!(matches!(dismount::run(&mut game), ControlFlow::Break(())));
    let player = game.player.as_ref().unwrap();
    assert_eq!(game.riding, Some(7));
    assert_eq!(game.leave_calls, 1);
    assert_eq!(game.previous_position, Vec3::ZERO);
    assert_eq!(player.position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(player.velocity, Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(player.fall_distance, 8.0);
}

#[test]
fn missing_or_non_car_rows_fall_through_without_calling_the_hook() {
    for id in [None, Some(3), Some(2)] {
        let mut game = game();
        game.riding = id;
        if id == Some(2) {
            game.resident_entities.general.rows[0].type_slot = 0;
        }
        assert!(matches!(
            dismount::run(&mut game),
            ControlFlow::Continue(())
        ));
        assert_eq!(game.riding, id);
        assert_eq!(game.leave_calls, 0);
    }
}

#[test]
fn removed_car_falls_through_to_the_original_seat_cleanup() {
    let mut game = game();
    game.persist.removals.insert(commands::Target::General(7));
    assert!(matches!(
        dismount::run(&mut game),
        ControlFlow::Continue(())
    ));
    assert_eq!(game.riding, Some(7));
    assert_eq!(game.leave_calls, 0);
}

#[test]
fn dismounts_even_if_the_player_is_absent() {
    let mut game = game();
    game.player = None;
    assert!(matches!(dismount::run(&mut game), ControlFlow::Break(())));
    assert_eq!(game.riding, None);
    assert_eq!(game.leave_calls, 1);
}

fn roles(driver: Option<u128>, passenger: Option<u128>) -> attachments::Attachments {
    let mut value = nbt::Compound::new();
    for (key, uuid) in [("driver", driver), ("passenger", passenger)] {
        if let Some(uuid) = uuid {
            value.insert(
                key.to_owned(),
                nbt::Tag::IntArray(vec![
                    (uuid >> 96) as i32,
                    (uuid >> 64) as i32,
                    (uuid >> 32) as i32,
                    uuid as i32,
                ]),
            );
        }
    }
    let mut envelope = nbt::Compound::new();
    envelope.insert("value".to_owned(), nbt::Tag::Compound(value));
    let mut attachment = attachments::Attachments::default();
    attachment.set(envelope);
    attachment
}

fn guest(conn: u32, entity: i32, uuid: u128, vehicle: Option<u32>) -> Guest {
    Guest {
        conn,
        uuid,
        entity_id: entity,
        vehicle,
        vehicle_order: 0,
        position: [0.0; 3],
        previous_position: [0.0; 3],
        vehicle_good: None,
        on_ground: true,
        packets: RefCell::new(Vec::new()),
    }
}

fn remote_game() -> Game<'static> {
    let mut game = game();
    game.remote = Some(Remote {
        entity_id: 41,
        profile: 41,
        level_players: HashMap::from([(42, 1)]),
        passenger_vehicles: HashMap::from([(
            42,
            PassengerSeat {
                vehicle: 7,
                index: 0,
            },
        )]),
        entities: HashMap::from([(
            7,
            Tracked {
                kind: "vehicleuke:car",
            },
        )]),
        attachments: HashMap::new(),
    });
    game.mobs.push(Mob {
        id: 42,
        extra: Extra {
            mount: Some(7),
            passenger: true,
            vehicle_body: Some((99, 1.0, 2.0)),
        },
        body_yaw: 10.0,
        previous_body_yaw: 11.0,
        head_yaw: -23.0,
        position: Vec3::ZERO,
        previous: Vec3::ZERO,
        velocity: Vec3::new(1.0, 2.0, 3.0),
        fall_distance: 3.0,
        on_ground: true,
        removed: false,
    });
    game.resident_entities.general.rows[1].rotation = [75.0, -3.0];
    game.resident_entities.general.rows[1].previous_rotation = [60.0, -3.0];
    game
}

#[test]
fn remote_rider_follows_car_yaw_after_stock_body_turn_without_turning_the_head() {
    let mut game = remote_game();
    game.tick_remote_entities();
    let mob = &game.mobs[0];
    assert_eq!((mob.previous_body_yaw, mob.body_yaw), (60.0, 75.0));
    assert_eq!(mob.head_yaw, -23.0);
    assert_eq!(mob.extra.vehicle_body, None);
}

#[test]
fn remote_rider_interpolates_across_yaw_wrap_without_turning_the_head() {
    let mut game = remote_game();
    game.resident_entities.general.rows[1].rotation[0] = -170.0;
    game.resident_entities.general.rows[1].previous_rotation[0] = 170.0;
    game.tick_remote_entities();
    let mob = &game.mobs[0];
    assert_eq!((mob.previous_body_yaw, mob.body_yaw), (-190.0, -170.0));
    assert_eq!(mob.head_yaw, -23.0);
}

#[test]
fn remote_rider_leaves_non_car_and_unseated_players_alone() {
    for (slot, mount, passenger) in [(0, Some(7), true), (1, None, true), (1, Some(7), false)] {
        let mut game = remote_game();
        game.resident_entities.general.rows[1].type_slot = slot;
        game.mobs[0].extra.mount = mount;
        game.mobs[0].extra.passenger = passenger;
        game.tick_remote_entities();
        let mob = &game.mobs[0];
        assert_eq!(mob.body_yaw, 12.0);
        assert_eq!(mob.extra.vehicle_body, Some((99, 1.0, 2.0)));
    }
    let mut game = remote_game();
    game.remote.as_mut().unwrap().level_players.clear();
    game.tick_remote_entities();
    assert_eq!(game.mobs[0].body_yaw, 12.0);
}

#[test]
fn remote_rider_rejects_invalid_current_yaw_and_falls_back_for_invalid_previous_yaw() {
    let mut game = remote_game();
    game.resident_entities.general.rows[1].rotation[0] = f32::NAN;
    game.tick_remote_entities();
    assert_eq!(game.mobs[0].body_yaw, 12.0);
    let mut game = remote_game();
    game.resident_entities.general.rows[1].previous_rotation[0] = f32::NAN;
    game.tick_remote_entities();
    assert_eq!(
        (game.mobs[0].previous_body_yaw, game.mobs[0].body_yaw),
        (75.0, 75.0)
    );
}

#[test]
fn remote_rider_aligns_all_tracked_players_but_not_mobs_or_an_absent_remote() {
    let mut game = remote_game();
    let mut second = game.mobs[0].clone();
    second.id = 43;
    second.head_yaw = -44.0;
    game.remote.as_mut().unwrap().level_players.insert(43, 2);
    game.mobs.push(second);
    let mut not_player = game.mobs[0].clone();
    not_player.id = 44;
    game.mobs.push(not_player);
    game.tick_remote_entities();
    assert_eq!(game.mobs[0].body_yaw, 75.0);
    assert_eq!(game.mobs[1].body_yaw, 75.0);
    assert_eq!(game.mobs[1].head_yaw, -44.0);
    assert_eq!(game.mobs[2].body_yaw, 12.0);
    assert_eq!(game.mobs[2].extra.vehicle_body, Some((99, 1.0, 2.0)));
    game.remote = None;
    game.tick_remote_entities();
    assert!(game.mobs.iter().all(|mob| mob.body_yaw == 12.0));
}

#[test]
fn car_light_uses_chassis_and_roof_without_darkening_other_entities() {
    let mut game = game();
    game.world.light.insert([10, 65, -3], 0xE4);
    game.world.light.insert([10, 66, -3], 0x8F);
    let entity = EntityRenderState { id: 7 };
    assert_eq!(
        render_light::run(0x20, &game, &entity, [10, 64, -3]),
        0xF0E0
    );
    assert_eq!(
        render_light::run(0xF0F0, &game, &entity, [10, 64, -3]),
        0xF0F0
    );
    assert_eq!(
        render_light::run(0x20, &game, &EntityRenderState { id: 99 }, [10, 64, -3]),
        0x20
    );
    game.resident_entities.general.rows[1].type_slot = 0;
    assert_eq!(render_light::run(0x20, &game, &entity, [10, 64, -3]), 0x20);
}

#[test]
fn car_light_preserves_real_darkness_when_every_sample_is_dark() {
    let game = game();
    assert_eq!(
        render_light::run(0, &game, &EntityRenderState { id: 7 }, [10, 64, -3]),
        0
    );
}

#[test]
fn seat_mixins_share_the_same_yaw_aware_cushion_position() {
    let mut game = game();
    for (yaw, x, z) in [(0.0, 10.44, -3.00), (90.0, 10.0, -2.56)] {
        game.resident_entities.general.rows[1].rotation[0] = yaw;
        let ControlFlow::Break(Some(row)) = seat_row::run(&game, 7) else {
            panic!("missing row seat")
        };
        let ControlFlow::Break(Some(point)) = seat::run(&game, 7, Some(41)) else {
            panic!("missing passenger point")
        };
        assert!((row.position.x - x).abs() < 1e-6);
        assert!((row.position.z - z).abs() < 1e-6);
        assert!((point.x - x).abs() < 1e-6);
        assert!((point.z - z).abs() < 1e-6);
        assert_eq!(row.height, 0.75);
        assert_eq!(row.width, 2.76);
        assert_eq!(row.position.y, 64.0);
        assert_eq!(point.y, 64.75);
    }
}

#[test]
fn passenger_uses_the_opposite_seat_and_never_moves_the_driver() {
    let mut game = game();
    game.entity_attachments.insert(7, roles(Some(41), Some(42)));
    let driver =
        game::seats::vehicleuke_roles::point(&game.resident_entities.general.rows[1], true);
    let passenger =
        game::seats::vehicleuke_roles::point(&game.resident_entities.general.rows[1], false);
    assert!((driver.x - 10.44).abs() < 1e-9);
    assert!((passenger.x - 9.56).abs() < 1e-9);
    assert_eq!(driver.y, passenger.y);
    assert!((driver.z - -3.00).abs() < 1e-6);
    assert!((passenger.z - -2.90).abs() < 1e-6);
    game.lan = Some(Lan {
        hub: Hub {
            guests: Guests(vec![guest(1, 42, 42, Some(7))]),
        },
    });
    assert!(game::seats::vehicleuke_roles::driver(&game, 7, Some(41)));
    assert!(!game::seats::vehicleuke_roles::driver(&game, 7, Some(42)));
    assert!(matches!(capacity::run(&game, 7), ControlFlow::Break(2)));
    assert!(matches!(capacity::run(&game, 3), ControlFlow::Continue(())));
    let ControlFlow::Break(Some(point)) = seat::run(&game, 7, Some(42)) else {
        panic!("missing passenger seat")
    };
    assert!((point.x - passenger.x).abs() < 1e-9);
}

#[test]
fn remaining_guest_receives_updated_riders_and_host_is_not_dismounted() {
    let mut game = game();
    game.entity_attachments.insert(7, roles(Some(41), Some(43)));
    game.lan = Some(Lan {
        hub: Hub {
            guests: Guests(vec![guest(1, 42, 42, None), guest(2, 43, 43, Some(7))]),
        },
    });
    assert!(matches!(
        guest_leave::run(&game, 7),
        ControlFlow::Continue(())
    ));
    assert_eq!(game.riding, Some(7));
    let guests = &game.lan.as_ref().unwrap().hub.guests;
    assert!(guests[0].packets.borrow().is_empty());
    assert_eq!(
        guests[1].packets.borrow().as_slice(),
        &[packets::play::Clientbound::SetPassengers(
            packets::play::SetPassengers {
                vehicle: 7,
                passengers: vec![41, 43]
            }
        )]
    );
    assert!(matches!(dismount::run(&mut game), ControlFlow::Break(())));
    assert_eq!(game.riding, None);
    assert_eq!(game.leave_calls, 1);
}

#[test]
fn guest_boarding_counts_the_host_once_and_rejects_a_third_player() {
    let mut game = game();
    game.lan = Some(Lan {
        hub: Hub {
            guests: Guests(vec![guest(1, 42, 42, Some(7))]),
        },
    });
    assert!(matches!(
        guest_boarded::run(&mut game, 1, None),
        ControlFlow::Break(())
    ));
    let seated = &game.lan.as_ref().unwrap().hub.guests[0];
    assert_eq!(seated.vehicle, Some(7));
    assert!((seated.position[0] - 9.56).abs() < 1e-9);
    assert!((seated.position[1] - 64.15).abs() < 1e-9);
    game.lan
        .as_mut()
        .unwrap()
        .hub
        .guests
        .push(guest(2, 43, 43, Some(7)));
    assert!(matches!(
        guest_boarded::run(&mut game, 2, None),
        ControlFlow::Break(())
    ));
    assert_eq!(game.lan.as_ref().unwrap().hub.guests[1].vehicle, None);
    assert_eq!(game.riding, Some(7));
}

#[test]
fn guest_turn_recovers_the_outer_host_without_counting_the_current_guest_twice() {
    let mut game = game();
    let host = game.player.clone().unwrap();
    game.entity_attachments.insert(7, roles(Some(41), Some(42)));
    game.lan = Some(Lan {
        hub: Hub {
            guests: Guests(vec![guest(1, 42, 42, Some(7))]),
        },
    });
    game.lan_acting = Some(1);
    game.lan_acting_entity = Some(42);
    game.lan_acting_uuid = Some(42);
    game.lan_outer_players.push(Outer { player: Some(host) });
    game.lan_outer_ridings.push(Some(7));
    game.player.as_mut().unwrap().entity_id = 42;
    assert_eq!(game::seats::vehicleuke_roles::host_id(&game), Some(41));
    assert!(game::seats::vehicleuke_roles::driver(&game, 7, Some(41)));
    assert!(!game::seats::vehicleuke_roles::driver(&game, 7, Some(42)));
    assert!(matches!(
        guest_boarded::run(&mut game, 1, None),
        ControlFlow::Break(())
    ));
    assert_eq!(game.lan.as_ref().unwrap().hub.guests[0].vehicle, Some(7));
    assert_eq!(game.riding, Some(7));
    game.lan
        .as_mut()
        .unwrap()
        .hub
        .guests
        .push(guest(2, 43, 43, Some(7)));
    assert!(matches!(
        guest_boarded::run(&mut game, 2, None),
        ControlFlow::Break(())
    ));
    assert_eq!(game.lan.as_ref().unwrap().hub.guests[1].vehicle, None);
}

#[test]
fn suspended_guest_uses_its_live_vehicle_instead_of_stored_link() {
    let mut game = game();
    game.lan = Some(Lan {
        hub: Hub {
            guests: Guests(vec![guest(1, 42, 42, Some(7)), guest(2, 43, 43, Some(7))]),
        },
    });
    game.lan.as_mut().unwrap().hub.guests[1].vehicle_order = 1;
    // The outer guest left the car before the inner guest's turn. Its hub
    // record still says `Some(7)`, while its suspended live vehicle is None.
    game.lan_guest_swaps = vec![1, 2];
    game.lan_acting = Some(2);
    game.lan_acting_entity = Some(43);
    game.lan_acting_uuid = Some(43);
    game.riding = Some(7);
    game.lan_outer_ridings = vec![None, None];
    use game::seats::vehicleuke_roles as roles;
    assert!(!roles::driver(&game, 7, Some(42)));
    assert!(roles::driver(&game, 7, Some(43)));
    assert_eq!(roles::remaining(&game, 7), vec![43]);
}

#[test]
fn lan_riding_orders_stored_roles_and_truncates_excess_links() {
    let mut game = game();
    game.entity_attachments.insert(7, roles(Some(41), Some(42)));
    let mut riding = lan::entity::Riding::default();
    riding.add(7, 42);
    riding.add(7, 41);
    riding.add(7, 43);
    lan_riding::run(&game, &mut riding);
    assert_eq!(riding.passengers[&7], [41, 42]);
    assert!(!riding.vehicle.contains_key(&43));
}

#[test]
fn remote_passenger_position_and_static_rider_are_separate_from_driver() {
    let mut game = remote_game();
    game.remote.as_mut().unwrap().level_players.insert(43, 2);
    game.remote.as_mut().unwrap().passenger_vehicles.insert(
        43,
        PassengerSeat {
            vehicle: 7,
            index: 1,
        },
    );
    game.remote
        .as_mut()
        .unwrap()
        .attachments
        .insert(attachments::Holder::Entity(7), roles(Some(1), Some(2)));
    let mut second = game.mobs[0].clone();
    second.id = 43;
    game.mobs.push(second);
    game.tick_remote_entities();
    let (a, b) = (&game.mobs[0], &game.mobs[1]);
    assert!(a.position.x > b.position.x);
    assert_eq!(a.position.y, b.position.y);
    assert_eq!(a.velocity, Vec3::ZERO);
    assert!(!a.on_ground);
    static_riders::run(&mut game, &HashMap::from([(7, vec![0, 1])]));
    assert!(game.mobs[0].position.x > game.mobs[1].position.x);
    assert_eq!(game.mobs[1].body_yaw, 75.0);
}

#[test]
fn remote_rider_recovers_after_generic_seating_and_interpolates_previous_seat() {
    use game::seats::vehicleuke_roles as seat_roles;
    let mut game = remote_game();
    game.remote.as_mut().unwrap().level_players.insert(43, 2);
    game.remote.as_mut().unwrap().passenger_vehicles.insert(
        43,
        PassengerSeat {
            vehicle: 7,
            index: 1,
        },
    );
    let mut second = game.mobs[0].clone();
    second.id = 43;
    game.mobs.push(second);
    game.resident_entities.general.rows[1].previous = Vec3::new(9.0, 63.0, -4.0);

    game.position_riders();

    let row = &game.resident_entities.general.rows[1];
    let driver = seat_roles::point(row, true);
    let passenger = seat_roles::point(row, false);
    let previous_driver = seat_roles::previous_point(row, true);
    let previous_passenger = seat_roles::previous_point(row, false);
    assert!((game.mobs[0].position.x - driver.x).abs() < 1e-6);
    assert!((game.mobs[1].position.x - passenger.x).abs() < 1e-6);
    assert!((game.mobs[0].previous.x - (previous_driver.x)).abs() < 1e-6);
    assert!((game.mobs[1].previous.x - (previous_passenger.x)).abs() < 1e-6);
    assert_ne!(game.mobs[0].position, game.mobs[1].position);
    assert_ne!(game.mobs[0].previous, game.mobs[0].position);
}

#[test]
fn missing_remote_order_does_not_assign_driver_to_every_rider() {
    use game::seats::vehicleuke_roles as seat_roles;
    let mut game = remote_game();
    game.riding = None;
    game.remote.as_mut().unwrap().passenger_vehicles.clear();
    game.remote.as_mut().unwrap().level_players.insert(43, 2);
    let mut second = game.mobs[0].clone();
    second.id = 43;
    game.mobs.push(second);

    assert!(seat_roles::driver(&game, 7, Some(42)));
    assert!(!seat_roles::driver(&game, 7, Some(43)));
}
