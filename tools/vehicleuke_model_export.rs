#![allow(dead_code)]
#[path = "../native/vehicleuke/src/model.rs"]
mod model;

use model::{Face, Material, Model, Part, V};
use std::{collections::HashMap, env, fs, path::Path};

type NormalMap = HashMap<(u8, [i32; 3]), Vec<V>>;

fn smoothing_group(material: Material) -> Option<u8> {
    match material {
        Material::Paint | Material::PaintLight => Some(1),
        Material::Tire | Material::Tread => Some(2),
        Material::Arch => Some(3),
        _ => None,
    }
}

fn position_key(v: V) -> [i32; 3] {
    v.map(|x| (x * 100_000.0).round() as i32)
}

fn normal_map(groups: &[(&Part, V)]) -> NormalMap {
    let mut normals = NormalMap::new();
    for (part, offset) in groups {
        for face in &part.faces {
            if let Some(group) = smoothing_group(face.material) {
                let normal = face.normal();
                for point in face.points {
                    let key = (group, position_key(model::add(point, *offset)));
                    let entries = normals.entry(key).or_default();
                    if !entries.iter().any(|n| model::dot(*n, normal) > 0.9999) {
                        entries.push(normal);
                    }
                }
            }
        }
    }
    normals
}

fn vertex_normals(face: Face, offset: V, normals: &NormalMap) -> [V; 4] {
    let normal = face.normal();
    let Some(group) = smoothing_group(face.material) else {
        return [normal; 4];
    };
    face.points.map(|point| {
        let key = (group, position_key(model::add(point, offset)));
        let mut sum = normal;
        let mut count = 1.0;
        if let Some(candidates) = normals.get(&key) {
            for &candidate in candidates {
                if model::dot(normal, candidate) > 0.5 {
                    sum = model::add(sum, candidate);
                    count += 1.0;
                }
            }
        }
        model::normalize(model::scale(sum, 1.0 / count))
    })
}

fn n(v: f32) -> String {
    if v.abs() < 0.000005 {
        "0".into()
    } else {
        format!("{v:.5}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
fn vec(v: V) -> String {
    format!("[{},{},{}]", n(v[0]), n(v[1]), n(v[2]))
}
fn array(values: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", values.into_iter().collect::<Vec<_>>().join(","))
}
fn avatar_json() -> String {
    let arm = |side, steering| {
        let a = model::avatar::arm(side, steering, false);
        array([n(a.x), n(a.z), n(a.bend)])
    };
    let leg = |right, pedal| {
        let l = model::avatar::leg(true, right, pedal);
        array([n(l.x), n(l.y), n(l.z), n(l.bend)])
    };
    let arms = (-28..=28).map(|i| {
        let steering = i as f32 / 28.0;
        array([arm(-1.0, steering), arm(1.0, steering)])
    });
    let grips = (-28..=28).map(|i| {
        let steering = i as f32 / 28.0;
        array([
            vec(model::steering_grip(steering, -1.0)),
            vec(model::steering_grip(steering, 1.0)),
        ])
    });
    let legs = (-100..=100).map(|i| {
        let pedal = i as f32 / 100.0;
        array([leg(true, pedal), leg(false, pedal)])
    });
    let feet = (-100..=100).map(|i| {
        let pedal = i as f32 / 100.0;
        array([
            vec(model::avatar::foot(true, true, pedal)),
            vec(model::avatar::foot(true, false, pedal)),
        ])
    });
    format!(
        "{{\"root\":{},\"scale\":{},\"arms\":{},\"grips\":{},\"legs\":{},\"feet\":{}}}",
        vec([model::SEAT_X, model::AVATAR_ROOT_Y, model::SEAT_Z]),
        n(model::AVATAR_SCALE / 16.0),
        array(arms),
        array(grips),
        array(legs),
        array(feet)
    )
}
fn json_part(p: &Part, offset: V, normal_offset: V, normals: &NormalMap) -> String {
    let faces = p
        .faces
        .iter()
        .map(|f| {
            let smooth = if smoothing_group(f.material).is_some() {
                format!(
                    ",[{}]",
                    vertex_normals(*f, normal_offset, normals)
                        .iter()
                        .map(|v| vec(*v))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            } else {
                String::new()
            };
            format!(
                "[\"{}\",{},{},{},{},[{}]{}]",
                f.material.name(),
                vec(model::add(f.points[0], offset)),
                vec(model::add(f.points[1], offset)),
                vec(model::add(f.points[2], offset)),
                vec(model::add(f.points[3], offset)),
                f.uv.iter().map(|v| n(*v)).collect::<Vec<_>>().join(","),
                smooth
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"name\":\"{}\",\"faces\":[{}]}}", p.name, faces)
}
fn json(m: &Model) -> String {
    let groups = m
        .parts
        .iter()
        .map(|p| (p, [0.0; 3]))
        .chain(m.wheels.iter().map(|w| (&w.part, w.center)))
        .collect::<Vec<_>>();
    let normals = normal_map(&groups);
    let parts = m
        .parts
        .iter()
        .map(|p| json_part(p, [0.0; 3], [0.0; 3], &normals))
        .collect::<Vec<_>>()
        .join(",");
    let wheels = m
        .wheels
        .iter()
        .map(|w| {
            format!(
                "{{\"name\":\"{}\",\"center\":{},\"faces\":{}}}",
                w.name,
                vec(w.center),
                json_part(&w.part, [0.0; 3], w.center, &normals)
                    .split_once("\"faces\":")
                    .unwrap()
                    .1
                    .trim_end_matches('}')
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let collision = model::collision()
        .iter()
        .map(|p| json_part(p, [0.0; 3], [0.0; 3], &NormalMap::new()))
        .collect::<Vec<_>>()
        .join(",");
    let materials = Material::ALL
        .iter()
        .map(|m| {
            let color = format!("#{:06X}", m.tint());
            let texture = m
                .sprite()
                .map(|s| s.rsplit('/').next().unwrap().to_owned())
                .map(|s| format!("\"{s}.png\""))
                .unwrap_or_else(|| "null".to_owned());
            format!(
                "{{\"name\":\"{}\",\"color\":\"{}\",\"texture\":{},\"emissive\":{}}}",
                m.name(),
                color,
                texture,
                m.unlit()
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let steering = format!(
        "{{\"center\":{},\"axis\":{},\"angle\":{}}}",
        vec(model::STEERING_CENTER),
        vec(model::STEERING_AXIS),
        n(model::STEERING_WHEEL_ANGLE)
    );
    let pedals = format!(
        "{{\"brake\":{},\"throttle\":{},\"angle\":{}}}",
        vec(model::pedal_pivot(false)),
        vec(model::pedal_pivot(true)),
        n(model::PEDAL_ANGLE)
    );
    format!(
        "{{\"parts\":[{}],\"wheels\":[{}],\"collision\":[{}],\"materials\":[{}],\"steering\":{},\"pedals\":{},\"avatar\":{}}}",
        parts,
        wheels,
        collision,
        materials,
        steering,
        pedals,
        avatar_json()
    )
}

fn obj(m: &Model, collision: bool) -> String {
    let mut out =
        String::from("# VehicleUke 0.2.5 — authored geometry; +Z front, +Y up\nmtllib car.mtl\n");
    let mut vertices = HashMap::<[i32; 3], usize>::new();
    let mut points = Vec::<V>::new();
    let mut index = |v: V| {
        let key = v.map(|x| (x * 100_000.0).round() as i32);
        if let Some(i) = vertices.get(&key) {
            return *i;
        }
        points.push(v);
        let i = points.len();
        vertices.insert(key, i);
        i
    };
    let mut groups = Vec::new();
    if collision {
        for p in model::collision() {
            groups.push((p.name, p.faces.clone(), [0.0; 3]));
        }
    } else {
        for p in &m.parts {
            groups.push((p.name, p.faces.clone(), [0.0; 3]));
        }
        for w in &m.wheels {
            groups.push((w.name, w.part.faces.clone(), w.center));
        }
    }
    let smoothing = if collision {
        NormalMap::new()
    } else {
        normal_map(
            &m.parts
                .iter()
                .map(|p| (p, [0.0; 3]))
                .chain(m.wheels.iter().map(|w| (&w.part, w.center)))
                .collect::<Vec<_>>(),
        )
    };
    let mut faces = Vec::new();
    let mut normals = Vec::new();
    let mut normal_ids = HashMap::<[i32; 3], usize>::new();
    let mut normal_index = |normal: V| {
        let key = position_key(normal);
        if let Some(&id) = normal_ids.get(&key) {
            return id;
        }
        normals.push(normal);
        let id = normals.len();
        normal_ids.insert(key, id);
        id
    };
    for (name, group, offset) in groups {
        faces.push(format!("o {name}"));
        let mut material = None;
        for f in group {
            if material != Some(f.material) {
                faces.push(format!("usemtl {}", f.material.name()));
                material = Some(f.material);
            }
            let ids = f.points.map(|p| index(model::add(p, offset)));
            let ns = vertex_normals(f, offset, &smoothing).map(&mut normal_index);
            let [a, b, c, d] = ids;
            let [na, nb, nc, nd] = ns;
            if a == d {
                faces.push(format!("f {a}/1/{na} {b}/2/{nb} {c}/3/{nc}"));
            } else {
                faces.push(format!("f {a}/1/{na} {b}/2/{nb} {c}/3/{nc} {d}/4/{nd}"));
            }
        }
    }
    for p in points {
        out.push_str(&format!("v {} {} {}\n", n(p[0]), n(p[1]), n(p[2])));
    }
    out.push_str("vt 0 1\nvt 0 0\nvt 1 0\nvt 1 1\n");
    for p in normals {
        out.push_str(&format!("vn {} {} {}\n", n(p[0]), n(p[1]), n(p[2])));
    }
    out.push_str(&faces.join("\n"));
    out.push('\n');
    out
}

fn mtl() -> String {
    let mut out = String::from("# VehicleUke 0.2.5 materials; opaque, no glass\n");
    for m in Material::ALL {
        let c = m.tint();
        let rgb = [
            ((c >> 16) & 255) as f32 / 255.0,
            ((c >> 8) & 255) as f32 / 255.0,
            (c & 255) as f32 / 255.0,
        ];
        out.push_str(&format!(
            "newmtl {}\nKd {} {} {}\nKa 0.12 0.12 0.12\nKs {} {} {}\nNs {}\nd 1\nillum 2\n",
            m.name(),
            n(rgb[0]),
            n(rgb[1]),
            n(rgb[2]),
            if matches!(
                m,
                Material::Paint | Material::PaintLight | Material::PaintDark
            ) {
                "0.35"
            } else {
                "0.08"
            },
            if matches!(
                m,
                Material::Paint | Material::PaintLight | Material::PaintDark
            ) {
                "0.15"
            } else {
                "0.08"
            },
            if matches!(
                m,
                Material::Paint | Material::PaintLight | Material::PaintDark
            ) {
                "0.15"
            } else {
                "0.08"
            },
            if matches!(
                m,
                Material::Paint | Material::PaintLight | Material::PaintDark
            ) {
                64
            } else if matches!(m, Material::Rim | Material::Hub | Material::Metal) {
                90
            } else {
                12
            }
        ));
        if let Some(s) = m.sprite() {
            out.push_str(&format!(
                "map_Kd textures/{}.png\n",
                s.rsplit('/').next().unwrap()
            ));
        }
        if m.unlit() {
            out.push_str(&format!(
                "Ke {} {} {}\n",
                n(rgb[0] * 0.45),
                n(rgb[1] * 0.45),
                n(rgb[2] * 0.45)
            ));
        }
        out.push('\n');
    }
    out.trim_end().to_owned() + "\n"
}

fn write(path: &str, text: String) {
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, text).unwrap();
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let m = model::model();
    for i in 1..args.len() {
        match args[i].as_str() {
            "--json" => write(&args[i + 1], json(m)),
            "--obj" => write(&args[i + 1], obj(m, false)),
            "--collision" => write(&args[i + 1], obj(m, true)),
            "--mtl" => write(&args[i + 1], mtl()),
            _ => {}
        }
    }
    if args.len() == 1 {
        println!(
            "{} parts, {} wheels, {} faces",
            m.parts.len(),
            m.wheels.len(),
            m.face_count()
        );
    }
}
