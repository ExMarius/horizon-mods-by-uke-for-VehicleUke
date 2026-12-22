#![allow(dead_code)]
#[path = "../native/vehicleuke/src/model.rs"]
mod model;

use model::{Material, Model, Part, V};
use std::{collections::HashMap, env, fs, path::Path};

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
fn json_part(p: &Part, offset: V) -> String {
    let faces = p
        .faces
        .iter()
        .map(|f| {
            format!(
                "[\"{}\",{},{},{},{},[{}]]",
                f.material.name(),
                vec(model::add(f.points[0], offset)),
                vec(model::add(f.points[1], offset)),
                vec(model::add(f.points[2], offset)),
                vec(model::add(f.points[3], offset)),
                f.uv.iter().map(|v| n(*v)).collect::<Vec<_>>().join(",")
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{\"name\":\"{}\",\"faces\":[{}]}}", p.name, faces)
}
fn json(m: &Model) -> String {
    let parts = m
        .parts
        .iter()
        .map(|p| json_part(p, [0.0; 3]))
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
                json_part(&w.part, [0.0; 3])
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
        .map(|p| json_part(p, [0.0; 3]))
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
    format!(
        "{{\"parts\":[{}],\"wheels\":[{}],\"collision\":[{}],\"materials\":[{}]}}",
        parts, wheels, collision, materials
    )
}

fn obj(m: &Model, collision: bool) -> String {
    let mut out =
        String::from("# VehicleUke 0.2.0 — authored geometry; +Z front, +Y up\nmtllib car.mtl\n");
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
    let mut faces = Vec::new();
    let mut normals = Vec::new();
    for (name, group, offset) in groups {
        faces.push(format!("o {name}"));
        let mut material = None;
        for f in group {
            if material != Some(f.material) {
                faces.push(format!("usemtl {}", f.material.name()));
                material = Some(f.material);
            }
            let ids = f.points.map(|p| index(model::add(p, offset)));
            normals.push(f.normal());
            let ni = normals.len();
            let a = ids[0];
            let b = ids[1];
            let c = ids[2];
            let d = ids[3];
            if a == d {
                faces.push(format!("f {a}/1/{ni} {b}/2/{ni} {c}/3/{ni}"));
            } else {
                faces.push(format!("f {a}/1/{ni} {b}/2/{ni} {c}/3/{ni} {d}/4/{ni}"));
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
    let mut out = String::from("# VehicleUke 0.2.0 materials; opaque, no glass\n");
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
