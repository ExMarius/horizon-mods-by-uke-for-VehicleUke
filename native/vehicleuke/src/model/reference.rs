//! Deterministic reader for the attributed Huracán EVO mesh and atlas.
use super::*;

#[path = "reference_materials.rs"]
mod materials;

#[derive(Clone, Copy, Debug)]
pub struct ReferenceMaterial {
    pub name: &'static str,
    pub fallback: u32,
    pub emissive: bool,
    pub translucent: bool,
    pub cutout: bool,
    pub alpha: f32,
    pub shine: f32,
    /// Top-left corner and square side of the material tile in the 512×512 atlas.
    pub tile: [u16; 3],
}

pub const fn material(index: u8) -> &'static ReferenceMaterial {
    &materials::MATERIALS[index as usize]
}

pub const MATERIAL_COUNT: usize = materials::MATERIALS.len();
pub const ATLAS_SIZE: u32 = 512;
pub const ATLAS: &[u8] = include_bytes!("../../assets/vehicleuke/model/huracan.rgba");
pub const MESH: &[u8] = include_bytes!("../../assets/vehicleuke/model/huracan.mesh");

const PARTS: [&str; 50] = [
    "body_shell",
    "hood",
    "rear_deck",
    "front_bumper",
    "rear_bumper",
    "front_grille",
    "rear_grille",
    "front_light_left",
    "front_light_right",
    "rear_light_left",
    "rear_light_right",
    "door_left",
    "door_right",
    "sill_left",
    "sill_right",
    "cabin_frame",
    "mirror_left",
    "mirror_right",
    "windshield",
    "side_glass_left",
    "side_glass_right",
    "rear_glass",
    "underbody",
    "engine",
    "exterior_details",
    "interior_floor",
    "seat_driver",
    "seat_passenger",
    "dashboard",
    "instrument_cluster",
    "cockpit_display",
    "steering_column",
    "steering_wheel",
    "center_console",
    "gear_shifter",
    "handbrake",
    "pedals_driver",
    "pedal_brake",
    "pedal_throttle",
    "pedal_clutch",
    "footrest_passenger",
    "door_interior_left",
    "door_interior_right",
    "roof_interior",
    "wheel_front_left",
    "wheel_front_right",
    "wheel_rear_left",
    "wheel_rear_right",
    "front_plate",
    "rear_plate",
];

const WHEEL_IDS: [usize; 4] = [44, 45, 46, 47];

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn i16_at(bytes: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn wheel_center(id: usize) -> V {
    match id {
        44 => [WHEEL_X, WHEEL_Y, WHEEL_FRONT_Z],
        45 => [-WHEEL_X, WHEEL_Y, WHEEL_FRONT_Z],
        46 => [WHEEL_X, WHEEL_REAR_Y, WHEEL_REAR_Z],
        47 => [-WHEEL_X, WHEEL_REAR_Y, WHEEL_REAR_Z],
        _ => [0.0; 3],
    }
}

fn double_sided(id: usize) -> bool {
    (25..=43).contains(&id)
}

fn pedal_shift(id: usize) -> f32 {
    match id {
        37 => -0.10,
        38 => -0.15,
        39 => -0.08,
        _ => 0.0,
    }
}

fn vertex(bytes: &[u8], at: usize) -> (V, [i8; 3], [u16; 2]) {
    let position = [
        i16_at(bytes, at) as f32 / 10_000.0,
        i16_at(bytes, at + 2) as f32 / 10_000.0,
        i16_at(bytes, at + 4) as f32 / 10_000.0,
    ];
    let normal = [
        bytes[at + 6] as i8,
        bytes[at + 7] as i8,
        bytes[at + 8] as i8,
    ];
    let uv = [u16_at(bytes, at + 9), u16_at(bytes, at + 11)];
    (position, normal, uv)
}

pub fn build() -> Model {
    assert_eq!(&MESH[..4], b"VUHC");
    assert_eq!(u16_at(MESH, 4), 1);
    assert_eq!(ATLAS.len(), (ATLAS_SIZE * ATLAS_SIZE * 4) as usize);
    let count = u16_at(MESH, 6) as usize;
    let mut parts: Vec<Option<Part>> = (0..PARTS.len()).map(|_| None).collect();
    let mut at = 8;
    for _ in 0..count {
        let part_id = MESH[at] as usize;
        let material = MESH[at + 1];
        let vertices = u16_at(MESH, at + 2) as usize;
        let triangles = u16_at(MESH, at + 4) as usize;
        at += 6;
        let part = parts[part_id].get_or_insert_with(|| {
            let mut part = Part::new(PARTS[part_id]);
            part.double_sided = double_sided(part_id);
            part
        });
        let mut decoded = Vec::with_capacity(vertices);
        for _ in 0..vertices {
            let (mut position, normal, uv) = vertex(MESH, at);
            if WHEEL_IDS.contains(&part_id) {
                position = sub(position, wheel_center(part_id));
            }
            position[2] += pedal_shift(part_id);
            decoded.push((position, normal, uv));
            at += 13;
        }
        for _ in 0..triangles {
            let a = u16_at(MESH, at) as usize;
            let b = u16_at(MESH, at + 2) as usize;
            let c = u16_at(MESH, at + 4) as usize;
            at += 6;
            let face = Face {
                points: [decoded[a].0, decoded[b].0, decoded[c].0, decoded[a].0],
                material: Material::Reference(material),
                uv: FULL_UV,
                reference: Some(ReferenceFace {
                    uv: [decoded[a].2, decoded[b].2, decoded[c].2],
                    normals: [decoded[a].1, decoded[b].1, decoded[c].1],
                }),
            };
            if face.area() > 1e-9 {
                part.faces.push(face);
            }
        }
    }
    assert_eq!(at, MESH.len());
    let mut body = Vec::new();
    let mut wheels = Vec::new();
    for (id, part) in parts.into_iter().enumerate() {
        let Some(part) = part else { continue };
        if WHEEL_IDS.contains(&id) {
            wheels.push(Wheel {
                name: PARTS[id],
                center: wheel_center(id),
                part,
            });
        } else if !part.faces.is_empty() {
            body.push(part);
        }
    }
    assert_eq!(wheels.len(), 4);
    Model {
        parts: body,
        wheels,
    }
}
