//! Standalone regression tests for the exact VehicleUke dismount mixin.
//! The launcher's patched game is a separate rustc crate: cargo test for the mod does not compile
//! helpers. This harness reproduces its mutable callback and the borrowed resident row without SDK downloads.
use std::{collections::HashSet, marker::PhantomData, ops::ControlFlow};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Vec3 {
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

struct Game<'a> {
    riding: Option<u32>,
    resident_entities: Resident,
    persist: Persist,
    player: Option<Player>,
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
}

mod dismount {
    use super::{Game, Vec3};
    include!("../native/vehicleuke/src/mixins/seat_dismount.rs");

    pub(super) fn run(game: &mut Game<'_>) -> std::ops::ControlFlow<()> {
        car_dismount(game)
    }
}

fn row(id: u32, slot: usize, position: Vec3) -> Row {
    Row {
        id,
        type_slot: slot,
        position,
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
    assert_eq!(player.position, Vec3::new(10.0, 65.25, -3.0));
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
