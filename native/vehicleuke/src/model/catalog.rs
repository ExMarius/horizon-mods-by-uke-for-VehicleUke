//! Generic VUCA reader and the 25-car catalog.
//!
//! The original Huracán uses the specialized `reference` reader. Every other
//! entry uses the same static, normalized VUCA representation produced by
//! `tools/vehicleuke_reference/convert_catalog.mjs`.
use super::{FULL_UV, Face, Model, Part, ReferenceFace, V, Wheel, reference, sub};
use std::sync::LazyLock;

#[path = "catalog_data.rs"]
mod data;
pub use data::CARS;

pub const CAR_COUNT: usize = 25;
pub const ATLAS_SIZE: u32 = 512;

pub struct CatalogCar {
    pub id: u8,
    pub slug: &'static str,
    pub name: &'static str,
    pub atlas: &'static [u8],
    pub mesh: &'static [u8],
    pub materials: &'static [super::reference::ReferenceMaterial],
    pub double_sided: &'static [bool],
    pub model: LazyLock<Model>,
}

impl CatalogCar {
    pub fn model(&self) -> &Model {
        &self.model
    }

    pub fn material(&self, index: u16) -> Option<&'static super::reference::ReferenceMaterial> {
        let materials: &'static [super::reference::ReferenceMaterial] = self.materials;
        materials.get(index as usize)
    }

    pub fn double_sided(&self, index: u16) -> bool {
        self.double_sided
            .get(index as usize)
            .copied()
            .unwrap_or(false)
    }
}

pub fn car(id: u8) -> Option<&'static CatalogCar> {
    CARS.get(id as usize)
}

/// Accept either a catalog slug or its stable numeric ID. Matching is
/// case-insensitive so `/vehicle spawn BMW-M2` is convenient in chat.
pub fn by_name(name: &str) -> Option<&'static CatalogCar> {
    let name = name.trim();
    if let Ok(id) = name.parse::<u8>() {
        return car(id);
    }
    CARS.iter().find(|car| car.slug.eq_ignore_ascii_case(name))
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

/// Decode one VUCA mesh. The converter writes 32-bit chunk indices because a
/// single material can contain more than 65,535 vertices. Version 2 stores a
/// wheel group table with each pivot, so wheel vertices decode relative to their
/// own centre and every model can rotate its wheels.
const WHEEL_NAMES: [&str; 4] = [
    "catalog_wheel_rear_right",
    "catalog_wheel_rear_left",
    "catalog_wheel_front_right",
    "catalog_wheel_front_left",
];

fn f32_at(bytes: &[u8], at: usize) -> f32 {
    f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn build_catalog(
    id: u8,
    mesh: &[u8],
    atlas: &[u8],
    materials: &[super::reference::ReferenceMaterial],
    double_sided: &[bool],
) -> Model {
    assert!(mesh.len() >= 9, "truncated VUCA header");
    assert_eq!(&mesh[..4], b"VUCA");
    assert_eq!(u16_at(mesh, 4), 2, "unsupported VUCA version");
    assert_eq!(u16_at(mesh, 6) as usize, materials.len());
    assert_eq!(atlas.len(), (ATLAS_SIZE * ATLAS_SIZE * 4) as usize);
    assert_eq!(materials.len(), double_sided.len());

    // Version 2 stores each wheel pivot before the material records.
    let wheel_count = mesh[8] as usize;
    assert!(wheel_count <= WHEEL_NAMES.len(), "too many VUCA wheels");
    let mut at = 9;
    let mut groups = Vec::with_capacity(wheel_count);
    let mut wheels = Vec::with_capacity(wheel_count);
    for _ in 0..wheel_count {
        assert!(at + 17 <= mesh.len(), "truncated VUCA wheel table");
        let group = mesh[at];
        assert!((1..=4).contains(&group), "invalid VUCA wheel group");
        let center = [
            f32_at(mesh, at + 1),
            f32_at(mesh, at + 5),
            f32_at(mesh, at + 9),
        ];
        let radius = f32_at(mesh, at + 13);
        at += 17;
        assert!(
            center.iter().all(|value| value.is_finite()),
            "non-finite VUCA wheel pivot"
        );
        assert!(
            radius.is_finite() && radius > 0.0,
            "invalid VUCA wheel radius"
        );
        assert!(
            groups.iter().all(|(existing, _)| *existing != group),
            "duplicate VUCA wheel group"
        );
        groups.push((group, wheels.len()));
        wheels.push(Wheel {
            name: WHEEL_NAMES[(group - 1) as usize],
            center,
            part: Part::new("catalog_wheel"),
        });
    }

    // VUCA stores one 48-byte material record per material before the chunks.
    let records = materials
        .len()
        .checked_mul(48)
        .expect("VUCA material record overflow");
    assert!(at + records <= mesh.len(), "truncated VUCA materials");
    at += records;
    let mut parts = Vec::new();
    while at < mesh.len() {
        assert!(at + 15 <= mesh.len(), "truncated VUCA chunk");
        let group = mesh[at];
        let material = u16_at(mesh, at + 1) as usize;
        let vertices = u32_at(mesh, at + 3) as usize;
        let triangles = u32_at(mesh, at + 7) as usize;
        at += 15;
        let wheel = if group == 0 {
            None
        } else {
            let Some((_, index)) = groups.iter().find(|(existing, _)| *existing == group) else {
                panic!("unpivoted wheel group in VUCA mesh");
            };
            Some(*index)
        };
        assert!(material < materials.len(), "invalid VUCA material");
        assert!(vertices > 0 && triangles > 0, "empty VUCA chunk");
        let vertex_bytes = vertices.checked_mul(13).expect("VUCA vertex byte overflow");
        let index_bytes = triangles.checked_mul(12).expect("VUCA index byte overflow");
        assert!(
            at + vertex_bytes + index_bytes <= mesh.len(),
            "truncated VUCA chunk"
        );

        let mut decoded = Vec::with_capacity(vertices);
        for _ in 0..vertices {
            let (mut position, normal, uv) = vertex(mesh, at);
            if let Some(index) = wheel {
                position = sub(position, wheels[index].center);
            }
            decoded.push((position, normal, uv));
            at += 13;
        }
        let mut indices = Vec::with_capacity(triangles * 3);
        for _ in 0..triangles {
            for _ in 0..3 {
                let index = u32_at(mesh, at) as usize;
                assert!(index < vertices, "VUCA index out of bounds");
                indices.push(index);
                at += 4;
            }
        }

        let mut part = Part::new(if wheel.is_some() {
            "catalog_wheel"
        } else {
            "catalog_body"
        });
        part.double_sided = double_sided[material];
        for triangle in indices.chunks_exact(3) {
            let a = triangle[0];
            let b = triangle[1];
            let c = triangle[2];
            let face = Face {
                points: [decoded[a].0, decoded[b].0, decoded[c].0, decoded[a].0],
                material: super::Material::Catalog(id, material as u16),
                uv: FULL_UV,
                reference: Some(ReferenceFace {
                    uv: [decoded[a].2, decoded[b].2, decoded[c].2],
                    normals: [decoded[a].1, decoded[b].1, decoded[c].1],
                }),
            };
            if face.points.into_iter().flatten().all(f32::is_finite) && face.area() > 1e-9 {
                part.faces.push(face);
            }
        }
        match wheel {
            Some(index) => {
                wheels[index].part.double_sided |= part.double_sided;
                wheels[index].part.faces.append(&mut part.faces);
            }
            None => parts.push(part),
        }
    }
    assert_eq!(at, mesh.len(), "trailing bytes in VUCA mesh");
    for wheel in &wheels {
        assert!(!wheel.part.faces.is_empty(), "empty VUCA wheel group");
    }
    Model { parts, wheels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_stable_ids_and_names() {
        assert_eq!(CARS.len(), CAR_COUNT);
        for (id, car) in CARS.iter().enumerate() {
            assert_eq!(car.id as usize, id);
            assert!(!car.slug.is_empty());
            assert!(!car.name.is_empty());
            assert_eq!(car.atlas.len(), (ATLAS_SIZE * ATLAS_SIZE * 4) as usize);
            assert!(by_name(car.slug).is_some());
            assert!(by_name(&id.to_string()).is_some());
        }
        assert!(by_name("not-a-car").is_none());
    }

    #[test]
    fn every_generic_mesh_decodes_with_wheel_pivots() {
        for car in CARS.iter().skip(1) {
            let model = car.model();
            assert!(!model.parts.is_empty(), "{}", car.slug);
            assert_eq!(model.wheels.len(), 4, "{}", car.slug);
            assert!(model.face_count() > 0, "{}", car.slug);
            let [lo, hi] = model.bounds();
            assert!(lo.into_iter().chain(hi).all(f32::is_finite), "{}", car.slug);
            assert!(hi[2] - lo[2] <= 5.161, "{}", car.slug);
            assert!(hi[0] - lo[0] <= 2.601, "{}", car.slug);
            assert!(hi[1] - lo[1] <= 1.551, "{}", car.slug);
            for (index, wheel) in model.wheels.iter().enumerate() {
                assert!(
                    wheel.center.iter().all(|value| value.is_finite()),
                    "{}",
                    car.slug
                );
                assert!(!wheel.part.faces.is_empty(), "{}", car.slug);
                assert_eq!(wheel.center[2] > 0.0, index >= 2, "{}", car.slug);
                // The pivot must sit on the wheel axis, and the tire must stay centred.
                let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for face in &wheel.part.faces {
                    for point in face.points {
                        for axis in 0..3 {
                            lo[axis] = lo[axis].min(point[axis]);
                            hi[axis] = hi[axis].max(point[axis]);
                        }
                    }
                }
                let mid = [0, 1, 2].map(|axis| (lo[axis] + hi[axis]) * 0.5);
                assert!(
                    mid[0].abs() < 0.01 && mid[1].abs() < 0.01 && mid[2].abs() < 0.01,
                    "{}: wheel {} geometry is off-centre: {:?}",
                    car.slug,
                    index,
                    mid
                );
            }
        }
    }
}
