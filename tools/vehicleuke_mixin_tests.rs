//! Standalone regression tests for VehicleUke's dismount and remote-rider mixins.
//! The launcher's patched game is a separate rustc crate: cargo test for the mod does not compile
//! helpers. This harness reproduces mutable callbacks and the borrowed resident rows without SDK downloads.
use std::{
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

mod general {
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
    pub(crate) use crate::general;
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

struct Player {
    position: Vec3,
    velocity: Vec3,
    fall_distance: f64,
}

#[derive(Default)]
struct Remote {
    level_players: HashMap<i32, u128>,
    entities: HashMap<i32, Tracked>,
}

struct Tracked {
    kind: &'static str,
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

    fn tick_remote_entities_body(&mut self) {
        for mob in &mut self.mobs {
            mob.body_yaw = 12.0; // Stock remote_player_head_turn ran inside the entity tick.
        }
    }

    fn tick_remote_entities(&mut self) {
        self.tick_remote_entities_body();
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
    use super::Game;
    include!("../native/vehicleuke/src/mixins/remote_rider.rs");

    pub(super) fn run(game: &mut Game<'_>) {
        remote_rider(game);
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

    pub(super) fn run(game: &Game<'_>, id: u32) -> std::ops::ControlFlow<Option<glam::DVec3>> {
        seat(game, id)
    }
}

fn row(id: u32, slot: usize, position: Vec3) -> Row {
    Row {
        id,
        type_slot: slot,
        position,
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

fn remote_game() -> Game<'static> {
    let mut game = game();
    game.remote = Some(Remote {
        level_players: HashMap::from([(42, 1)]),
        entities: HashMap::new(),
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
    for (yaw, x, z) in [(0.0, 10.44, -2.85), (90.0, 9.85, -2.56)] {
        game.resident_entities.general.rows[1].rotation[0] = yaw;
        let ControlFlow::Break(Some(row)) = seat_row::run(&game, 7) else {
            panic!("missing row seat")
        };
        let ControlFlow::Break(Some(point)) = seat::run(&game, 7) else {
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
