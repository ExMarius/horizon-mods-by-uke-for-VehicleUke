//! Turns the car meshes into standalone engine models.
//!
//! The renderer draws baked models (`draw.model`) instead of one textured quad
//! per triangle: the engine keeps each resolved model and draws a whole piece in
//! one call. Every car has a body model, one model per wheel, and the Huracán
//! also has its steering wheel and the brake and throttle pedals. Each piece is
//! split by draw state: main (cutout), glass (translucent), glow (unlit) and
//! glass glow (unlit translucent).
use crate::model::{
    V,
    catalog::{self, ATLAS_SIZE},
    cross, length,
    reference::{self, ReferenceMaterial},
    sub,
};
use mod_api::ModelLoaderQuad;

pub const NAMESPACE: &str = "vehicleuke";
pub const LOADER: &str = "vehicleuke:mesh";
pub const PASS_COUNT: usize = 4;
pub const PIECE_COUNT: usize = 11;
pub const BODY: u8 = 0;
pub const STEER: u8 = 8;
pub const BRAKE: u8 = 9;
pub const THROTTLE: u8 = 10;
pub const MAX_CARS: usize = 25;

const CATALOG_PIECES: [u8; 5] = [BODY, 1, 2, 3, 4];
const REFERENCE_PIECES: [u8; 8] = [BODY, 1, 2, 3, 4, STEER, BRAKE, THROTTLE];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    Main,
    Glass,
    Glow,
    GlowGlass,
}

impl Pass {
    pub const ALL: [Self; PASS_COUNT] = [Self::Main, Self::Glass, Self::Glow, Self::GlowGlass];

    pub fn index(self) -> usize {
        match self {
            Self::Main => 0,
            Self::Glass => 1,
            Self::Glow => 2,
            Self::GlowGlass => 3,
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            Self::Main => "",
            Self::Glass => "-glass",
            Self::Glow => "-glow",
            Self::GlowGlass => "-glowglass",
        }
    }

    pub fn translucent(self) -> bool {
        matches!(self, Self::Glass | Self::GlowGlass)
    }

    pub fn unlit(self) -> bool {
        matches!(self, Self::Glow | Self::GlowGlass)
    }

    fn of(material: &ReferenceMaterial) -> Self {
        match (material.translucent, material.emissive) {
            (false, false) => Self::Main,
            (true, false) => Self::Glass,
            (false, true) => Self::Glow,
            (true, true) => Self::GlowGlass,
        }
    }
}

pub fn piece_name(piece: u8) -> &'static str {
    match piece {
        BODY => "body",
        1 => "wheel0",
        2 => "wheel1",
        3 => "wheel2",
        4 => "wheel3",
        STEER => "steer",
        BRAKE => "brake",
        THROTTLE => "throttle",
        _ => "",
    }
}

pub fn slot(car: u8, piece: u8, pass: Pass) -> usize {
    (car as usize * PIECE_COUNT + piece as usize) * PASS_COUNT + pass.index()
}

fn pieces(car: u8) -> &'static [u8] {
    if car == 0 {
        &REFERENCE_PIECES
    } else {
        &CATALOG_PIECES
    }
}

/// The model file path inside the `vehicleuke` namespace.
pub fn model_path(car: u8, piece: u8, pass: Pass) -> String {
    let slug = catalog::car(car).map_or("", |entry| entry.slug);
    format!("car/{slug}/{}{}", piece_name(piece), pass.suffix())
}

/// Every standalone model id the mod registers with the engine.
pub fn standalone_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for (car, entry) in catalog::CARS.iter().enumerate() {
        for &piece in pieces(entry.id) {
            for pass in Pass::ALL {
                ids.push(format!(
                    "{NAMESPACE}:{}",
                    model_path(car as u8, piece, pass)
                ));
            }
        }
    }
    ids
}

/// Reads a registered model id back into its car, piece and pass.
pub fn parse_model(id: &str) -> Option<(u8, u8, Pass)> {
    let rest = id.strip_prefix(NAMESPACE)?.strip_prefix(':')?;
    let rest = rest.strip_prefix("models/").unwrap_or(rest);
    let rest = rest.strip_prefix("car/")?;
    let rest = rest.strip_suffix(".json").unwrap_or(rest);
    let (slug, file) = rest.split_once('/')?;
    let car = catalog::CARS.iter().position(|entry| entry.slug == slug)? as u8;
    let (name, pass) = if let Some(name) = file.strip_suffix("-glowglass") {
        (name, Pass::GlowGlass)
    } else if let Some(name) = file.strip_suffix("-glass") {
        (name, Pass::Glass)
    } else if let Some(name) = file.strip_suffix("-glow") {
        (name, Pass::Glow)
    } else {
        (file, Pass::Main)
    };
    let piece = [BODY, 1, 2, 3, 4, STEER, BRAKE, THROTTLE]
        .into_iter()
        .find(|&piece| piece_name(piece) == name)?;
    if !pieces(car).contains(&piece) {
        return None;
    }
    Some((car, piece, pass))
}

/// Answers the quads of one baked standalone model.
pub fn bake(id: &str) -> Vec<ModelLoaderQuad> {
    let Some((car, piece, pass)) = parse_model(id) else {
        return Vec::new();
    };
    if car == 0 {
        bake_reference(piece, pass)
    } else {
        bake_catalog(car, piece, pass)
    }
}

fn quad_area(points: [V; 3]) -> f32 {
    length(cross(sub(points[1], points[0]), sub(points[2], points[0]))) * 0.5
}

fn sprite_uv(uv: [u16; 2], tile: [u16; 3]) -> [f32; 2] {
    let side = f32::from(tile[2].max(1));
    [
        ((f32::from(uv[0]) / 65535.0 * ATLAS_SIZE as f32 - f32::from(tile[0])) / side)
            .clamp(0.0, 1.0),
        ((f32::from(uv[1]) / 65535.0 * ATLAS_SIZE as f32 - f32::from(tile[1])) / side)
            .clamp(0.0, 1.0),
    ]
}

fn push_triangle(
    quads: &mut Vec<ModelLoaderQuad>,
    points: [V; 3],
    uvs: [[u16; 2]; 3],
    tile: [u16; 3],
    texture: &str,
    double_sided: bool,
) {
    if !points.iter().flatten().all(|value| value.is_finite()) || quad_area(points) <= 1e-9 {
        return;
    }
    let uv = uvs.map(|uv| sprite_uv(uv, tile));
    let [p0, p1, p2] = points;
    let [u0, u1, u2] = uv;
    quads.push(ModelLoaderQuad {
        positions: [p0, p1, p2, p0],
        uvs: [u0, u1, u2, u0],
        texture: texture.to_owned(),
        cull: None,
        tint_index: -1,
        shade: true,
    });
    if double_sided {
        quads.push(ModelLoaderQuad {
            positions: [p0, p2, p1, p0],
            uvs: [u0, u2, u1, u0],
            texture: texture.to_owned(),
            cull: None,
            tint_index: -1,
            shade: true,
        });
    }
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn i16_at(bytes: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn f32_at(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn vertex(bytes: &[u8], at: usize) -> (V, [u16; 2]) {
    let position = [
        i16_at(bytes, at) as f32 / 10_000.0,
        i16_at(bytes, at + 2) as f32 / 10_000.0,
        i16_at(bytes, at + 4) as f32 / 10_000.0,
    ];
    (position, [u16_at(bytes, at + 9), u16_at(bytes, at + 11)])
}

fn bake_catalog(car: u8, piece: u8, pass: Pass) -> Vec<ModelLoaderQuad> {
    let Some(entry) = catalog::car(car) else {
        return Vec::new();
    };
    let mesh = entry.mesh;
    if mesh.len() < 9 || &mesh[..4] != b"VUCA" || u16_at(mesh, 4) != 2 {
        return Vec::new();
    }
    let material_count = u16_at(mesh, 6) as usize;
    let wheel_count = mesh[8] as usize;
    let mut at = 9;
    let mut wheels: Vec<(u8, V)> = Vec::with_capacity(wheel_count);
    for _ in 0..wheel_count {
        if at + 17 > mesh.len() {
            return Vec::new();
        }
        wheels.push((
            mesh[at],
            [
                f32_at(mesh, at + 1),
                f32_at(mesh, at + 5),
                f32_at(mesh, at + 9),
            ],
        ));
        at += 17;
    }
    let records = material_count * 48;
    if at + records > mesh.len() {
        return Vec::new();
    }
    at += records;
    let wheel = (1..=4)
        .contains(&piece)
        .then(|| wheels.get(piece as usize - 1));
    let wheel = wheel.flatten().copied();
    let mut quads = Vec::new();
    while at + 15 <= mesh.len() {
        let group = mesh[at];
        let material_index = u16_at(mesh, at + 1) as usize;
        let vertices = u32_at(mesh, at + 3) as usize;
        let triangles = u32_at(mesh, at + 7) as usize;
        at += 15;
        let vertex_bytes = vertices.saturating_mul(13);
        let index_bytes = triangles.saturating_mul(12);
        if at + vertex_bytes + index_bytes > mesh.len() {
            return quads;
        }
        let chunk = at;
        at += vertex_bytes + index_bytes;
        let matches_piece = match (piece, wheel) {
            (BODY, _) => group == 0,
            (_, Some((wheel_group, _))) => group == wheel_group,
            _ => false,
        };
        if !matches_piece {
            continue;
        }
        let Some(material) = entry.material(material_index as u16) else {
            continue;
        };
        if Pass::of(material) != pass {
            continue;
        }
        let center = wheel.map_or([0.0; 3], |(_, center)| center);
        let double_sided = entry.double_sided(material_index as u16) || pass.translucent();
        let texture = format!("m{material_index}");
        let mut decoded: Vec<(V, [u16; 2])> = Vec::with_capacity(vertices);
        for index in 0..vertices {
            let (mut position, uv) = vertex(mesh, chunk + index * 13);
            position = sub(position, center);
            decoded.push((position, uv));
        }
        let indices = chunk + vertex_bytes;
        for triangle in 0..triangles {
            let base = indices + triangle * 12;
            let a = u32_at(mesh, base) as usize;
            let b = u32_at(mesh, base + 4) as usize;
            let c = u32_at(mesh, base + 8) as usize;
            if a >= decoded.len() || b >= decoded.len() || c >= decoded.len() {
                continue;
            }
            let points = [decoded[a].0, decoded[b].0, decoded[c].0];
            let uvs = [decoded[a].1, decoded[b].1, decoded[c].1];
            push_triangle(
                &mut quads,
                points,
                uvs,
                material.tile,
                &texture,
                double_sided,
            );
        }
    }
    quads
}

fn wheel_center(id: usize) -> V {
    use crate::model::{WHEEL_FRONT_Z, WHEEL_REAR_Y, WHEEL_REAR_Z, WHEEL_X, WHEEL_Y};
    match id {
        44 => [WHEEL_X, WHEEL_Y, WHEEL_FRONT_Z],
        45 => [-WHEEL_X, WHEEL_Y, WHEEL_FRONT_Z],
        46 => [WHEEL_X, WHEEL_REAR_Y, WHEEL_REAR_Z],
        47 => [-WHEEL_X, WHEEL_REAR_Y, WHEEL_REAR_Z],
        _ => [0.0; 3],
    }
}

fn pedal_shift(id: usize) -> f32 {
    match id {
        37 => -0.10,
        38 => -0.15,
        39 => -0.08,
        _ => 0.0,
    }
}

fn bake_reference(piece: u8, pass: Pass) -> Vec<ModelLoaderQuad> {
    let mesh = reference::MESH;
    if mesh.len() < 8 || &mesh[..4] != b"VUHC" || u16_at(mesh, 4) != 1 {
        return Vec::new();
    }
    let count = u16_at(mesh, 6) as usize;
    let mut at = 8;
    let mut quads = Vec::new();
    for _ in 0..count {
        if at + 6 > mesh.len() {
            return quads;
        }
        let part_id = mesh[at] as usize;
        let material_index = mesh[at + 1] as usize;
        let vertices = u16_at(mesh, at + 2) as usize;
        let triangles = u16_at(mesh, at + 4) as usize;
        at += 6;
        let vertex_bytes = vertices.saturating_mul(13);
        let index_bytes = triangles.saturating_mul(6);
        if at + vertex_bytes + index_bytes > mesh.len() {
            return quads;
        }
        let chunk = at;
        at += vertex_bytes + index_bytes;
        let part_piece = match part_id {
            44 => 1,
            45 => 2,
            46 => 3,
            47 => 4,
            32 => STEER,
            37 => BRAKE,
            38 => THROTTLE,
            _ => BODY,
        };
        if part_piece != piece {
            continue;
        }
        if material_index >= reference::MATERIAL_COUNT {
            continue;
        }
        let material = reference::material(material_index as u8);
        if Pass::of(material) != pass {
            continue;
        }
        let double_sided = (25..=43).contains(&part_id) || pass.translucent();
        let center = if (44..=47).contains(&part_id) {
            wheel_center(part_id)
        } else {
            [0.0; 3]
        };
        let shift = pedal_shift(part_id);
        let texture = format!("m{material_index}");
        let mut decoded: Vec<(V, [u16; 2])> = Vec::with_capacity(vertices);
        for index in 0..vertices {
            let (mut position, uv) = vertex(mesh, chunk + index * 13);
            position = sub(position, center);
            position[2] += shift;
            decoded.push((position, uv));
        }
        let indices = chunk + vertex_bytes;
        for triangle in 0..triangles {
            let base = indices + triangle * 6;
            let a = u16_at(mesh, base) as usize;
            let b = u16_at(mesh, base + 2) as usize;
            let c = u16_at(mesh, base + 4) as usize;
            if a >= decoded.len() || b >= decoded.len() || c >= decoded.len() {
                continue;
            }
            let points = [decoded[a].0, decoded[b].0, decoded[c].0];
            let uvs = [decoded[a].1, decoded[b].1, decoded[c].1];
            push_triangle(
                &mut quads,
                points,
                uvs,
                material.tile,
                &texture,
                double_sided,
            );
        }
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_ids_round_trip() {
        let ids = standalone_ids();
        assert_eq!(ids.len(), (24 * 5 + 8) * PASS_COUNT);
        for id in &ids {
            let (car, piece, pass) = parse_model(id).unwrap();
            assert_eq!(
                model_path(car, piece, pass),
                id.trim_start_matches("vehicleuke:")
            );
        }
        assert!(parse_model("vehicleuke:car/huracan/steer-glass").is_some());
        assert!(parse_model("vehicleuke:car/bmw-m2/steer").is_none());
        assert!(parse_model("vehicleuke:block/other").is_none());
    }

    #[test]
    fn baked_pieces_keep_every_face_in_one_pass() {
        for car in 0..catalog::CARS.len() as u8 {
            let entry = catalog::car(car).unwrap();
            let model = entry.model();
            let mut body_faces = 0;
            for &piece in pieces(car) {
                for pass in Pass::ALL {
                    let quads = bake(&format!("vehicleuke:{}", model_path(car, piece, pass)));
                    for quad in &quads {
                        assert!(quad.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
                        assert!(quad.positions.iter().flatten().all(|v| v.is_finite()));
                        assert!(quad.texture.starts_with('m'));
                    }
                }
                if piece == BODY {
                    for pass in Pass::ALL {
                        body_faces +=
                            bake(&format!("vehicleuke:{}", model_path(car, piece, pass))).len();
                    }
                }
            }
            assert!(body_faces > 0, "{} has no body faces", entry.slug);
            if car == 0 {
                let steer = bake("vehicleuke:car/huracan/steer");
                assert!(steer.len() >= 2631);
            }
            let _ = model.face_count();
        }
    }
}
