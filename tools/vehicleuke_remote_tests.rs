//! Compile and exercise VehicleUke's remote-spawn helper against the latest GeneralRow layout.
#![allow(dead_code)]
extern crate self as horizon_client;
extern crate self as horizon_core;
extern crate self as horizon_protocol;

use std::{
    collections::{HashMap, HashSet},
    marker::PhantomData,
};

pub mod geometry {
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Vec3 {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    impl Vec3 {
        pub const fn new(x: f64, y: f64, z: f64) -> Self {
            Self { x, y, z }
        }
    }
}

pub mod lan {
    pub mod playerdata {
        pub fn uuid_ints(value: u128) -> [i32; 4] {
            [value as i32, 0, 0, 0]
        }
    }
}

pub mod join_seq {
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub enum JoinSeq {
        #[default]
        UNJOINED,
    }
}

pub mod general_entity {
    pub struct Spawn {
        pub id: i32,
        pub uuid: u128,
        pub kind: String,
        pub position: [f64; 3],
        pub velocity: [f64; 3],
        pub yaw: f32,
        pub pitch: f32,
    }

    pub enum Message {
        Spawn(Spawn),
    }

    pub fn decode(data: &[u8]) -> Result<Message, ()> {
        let (id, kind, position) = match data {
            b"car" => (7, "vehicleuke:car", [1.0, 2.0, 3.0]),
            b"car2" => (7, "vehicleuke:car", [4.0, 5.0, 6.0]),
            b"other" => (8, "other:car", [0.0; 3]),
            _ => return Err(()),
        };
        Ok(Message::Spawn(Spawn {
            id,
            uuid: 19,
            kind: kind.to_owned(),
            position,
            velocity: [0.1, 0.2, 0.3],
            yaw: 75.0,
            pitch: -3.0,
        }))
    }
}

mod general {
    use crate::{geometry::Vec3, join_seq::JoinSeq};

    pub struct Catalog;

    impl Catalog {
        pub fn slot(&self, kind: &str) -> Option<usize> {
            (kind == "vehicleuke:car").then_some(1)
        }

        pub fn key(&self, slot: usize) -> &'static str {
            if slot == 1 {
                "vehicleuke:car"
            } else {
                "other:car"
            }
        }

        pub fn payload_version(&self, slot: usize) -> u16 {
            assert_eq!(slot, 1);
            1
        }
    }

    pub fn general_type_catalog() -> &'static Catalog {
        &Catalog
    }

    #[derive(Debug)]
    pub struct GeneralRow {
        pub id: u32,
        pub uuid: [i32; 4],
        pub join: JoinSeq,
        pub type_slot: usize,
        pub position: Vec3,
        pub previous: Vec3,
        pub velocity: Vec3,
        pub rotation: [f32; 2],
        pub previous_rotation: [f32; 2],
        pub age: u32,
        pub dimensions_override: Option<(f64, f64)>,
        pub render_bounds_override: Option<[[f64; 3]; 2]>,
        pub pickable_override: Option<bool>,
        pub fall_distance: f64,
        pub payload_version: u16,
        pub payload_bytes: Vec<u8>,
        pub custom_name: Option<()>,
        pub custom_name_visible: bool,
        pub mount: Option<u32>,
        pub vehicle_order: i64,
        pub boarding_cooldown: i32,
        pub attachment_lifetime: (),
        pub base: (),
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

mod entity {
    use crate::{Aabb, general::GeneralRow};
    pub trait Entity {
        fn bounds(&self) -> Aabb;
    }
    impl Entity for GeneralRow {
        fn bounds(&self) -> Aabb {
            Aabb {
                min: self.position.x - 0.5,
                max: self.position.x + 0.5,
            }
        }
    }
}

struct Aabb {
    min: f64,
    max: f64,
}

fn ray_box(eye: [f64; 3], direction: [f64; 3], reach: f64, bounds: Aabb) -> Option<f64> {
    let distance = (bounds.min - eye[0]) / direction[0];
    (distance >= 0.0 && distance <= reach && bounds.max >= eye[0]).then_some(distance)
}

#[derive(Default)]
struct Remote {
    entities: HashMap<i32, Tracked>,
}

struct Tracked {
    kind: String,
}

#[derive(Default)]
struct Persist {
    removals: HashSet<commands::Target>,
}

#[derive(Default)]
struct General {
    rows: Vec<general::GeneralRow>,
}

#[derive(Default)]
struct Resident {
    general: General,
}

#[derive(Default)]
struct Game<'a> {
    remote: Option<Remote>,
    resident_entities: Resident,
    persist: Persist,
    aim: bool,
    chain: bool,
    lifetime: PhantomData<&'a ()>,
}

impl Game<'_> {
    fn aim(&self) -> Option<([f64; 3], [f64; 3])> {
        self.aim.then_some(([0.0; 3], [1.0, 0.0, 0.0]))
    }

    fn entity_interaction_range(&self) -> f64 {
        3.0
    }
    fn same_camera_vehicle_chain(&self, _: u32) -> bool {
        self.chain
    }
}

mod target {
    use super::{Game, ray_box};
    include!("../native/vehicleuke/src/mixins/target.rs");

    pub fn run(game: &Game<'_>, hits: Vec<(i32, f64, [f64; 3])>) -> Vec<(i32, f64, [f64; 3])> {
        target(hits, game)
    }
}

mod remote {
    use super::Game;
    include!("../native/vehicleuke/src/mixins/remote.rs");

    pub fn run(game: &mut Game<'_>, data: &[u8]) {
        remote(game, data);
    }
}

fn game() -> Game<'static> {
    Game {
        remote: Some(Remote::default()),
        aim: true,
        ..Game::default()
    }
}

#[test]
fn creates_the_car_with_the_current_general_row_fields() {
    let mut game = game();
    remote::run(&mut game, b"car");
    let row = &game.resident_entities.general.rows[0];
    assert_eq!(row.id, 7);
    assert_eq!(row.position, geometry::Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(row.previous, row.position);
    assert_eq!(row.rotation, [75.0, -3.0]);
    assert_eq!(row.previous_rotation, row.rotation);
    assert_eq!(
        row.render_bounds_override,
        Some([[-2.55, 0.0, -2.55], [2.55, 1.55, 2.55]])
    );
    assert_eq!(row.pickable_override, None);
}

#[test]
fn resets_pickability_and_pose_when_reusing_a_row() {
    let mut game = game();
    remote::run(&mut game, b"car");
    game.resident_entities.general.rows[0].pickable_override = Some(true);
    game.resident_entities.general.rows[0].payload_bytes = vec![1, 2, 3];
    remote::run(&mut game, b"car2");
    let rows = &game.resident_entities.general.rows;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].position, geometry::Vec3::new(4.0, 5.0, 6.0));
    assert_eq!(rows[0].pickable_override, None);
    assert!(rows[0].payload_bytes.is_empty());
}

#[test]
fn rejects_unknown_payloads_and_already_tracked_ids() {
    let mut game = game();
    remote::run(&mut game, b"invalid");
    remote::run(&mut game, b"other");
    game.remote.as_mut().unwrap().entities.insert(
        7,
        Tracked {
            kind: "vehicleuke:car".into(),
        },
    );
    remote::run(&mut game, b"car");
    assert!(game.resident_entities.general.rows.is_empty());
    game.remote = None;
    remote::run(&mut game, b"car");
    assert!(game.resident_entities.general.rows.is_empty());
}

#[test]
fn custom_target_replaces_stock_hit_without_duplicates_and_preserves_other_hits() {
    let mut game = game();
    remote::run(&mut game, b"car");
    game.remote.as_mut().unwrap().entities.insert(
        7,
        Tracked {
            kind: "vehicleuke:car".into(),
        },
    );
    let hits = target::run(&game, vec![(7, 1.25, [0.0; 3]), (9, 2.0, [0.0; 3])]);
    assert_eq!(hits, vec![(9, 2.0, [0.0; 3]), (7, 0.5, [1.0, 2.0, 3.0])]);
}

#[test]
fn custom_target_removes_a_stock_square_hit_when_the_car_bounds_do_not_hit() {
    let mut game = game();
    remote::run(&mut game, b"car2");
    game.remote.as_mut().unwrap().entities.insert(
        7,
        Tracked {
            kind: "vehicleuke:car".into(),
        },
    );
    let hits = target::run(&game, vec![(7, 1.25, [0.0; 3]), (9, 2.0, [0.0; 3])]);
    assert_eq!(hits, vec![(9, 2.0, [0.0; 3])]);
}

#[test]
fn custom_target_skips_a_removed_car_or_the_camera_vehicle_chain() {
    let mut game = game();
    remote::run(&mut game, b"car");
    game.remote = None;
    game.persist.removals.insert(commands::Target::General(7));
    assert!(target::run(&game, vec![]).is_empty());
    game.persist.removals.clear();
    game.chain = true;
    assert!(target::run(&game, vec![]).is_empty());
    game.chain = false;
    assert_eq!(target::run(&game, vec![]), vec![(7, 0.5, [1.0, 2.0, 3.0])]);
}
