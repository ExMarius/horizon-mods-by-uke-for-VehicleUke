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
    if let Some(reference) = face.reference {
        return [
            reference.normal(0),
            reference.normal(1),
            reference.normal(2),
            reference.normal(0),
        ];
    }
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
fn precise(v: f32) -> String {
    if v.abs() < 0.000000001 {
        "0".into()
    } else {
        format!("{v:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
fn precise_vec(v: V) -> String {
    format!("[{},{},{}]", precise(v[0]), precise(v[1]), precise(v[2]))
}
fn pose(v: f32) -> String {
    if v.abs() < 0.00005 {
        "0".into()
    } else {
        format!("{v:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
fn array(values: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", values.into_iter().collect::<Vec<_>>().join(","))
}
fn avatar_json() -> String {
    let arm = |side, steering, slim| {
        let a = model::arm_ik::arm(side, steering, slim);
        // Keep IK output stable across Rust/libm platforms; last-bit differences otherwise
        // change the generated asset even when the solved pose is visually identical.
        array([pose(a.x), pose(a.y), pose(a.z), pose(a.bend)])
    };
    let leg = |right, pedal| {
        let l = model::avatar::leg(true, right, pedal);
        array([pose(l.x), pose(l.y), pose(l.z), pose(l.bend)])
    };
    let arms = (-28..=28).map(|i| {
        let steering = i as f32 / 28.0;
        array([arm(-1.0, steering, false), arm(1.0, steering, false)])
    });
    let slim_arms = (-28..=28).map(|i| {
        let steering = i as f32 / 28.0;
        array([arm(-1.0, steering, true), arm(1.0, steering, true)])
    });
    let grips = (-28..=28).map(|i| {
        let steering = i as f32 / 28.0;
        array([
            precise_vec(model::steering_grip(steering, -1.0)),
            precise_vec(model::steering_grip(steering, 1.0)),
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
    let passenger_leg = |right| {
        let leg = model::avatar::leg(false, right, 0.0);
        array([pose(leg.x), pose(leg.y), pose(leg.z), pose(leg.bend)])
    };
    let passenger_arm = |side: f32| {
        array([
            n(-35.0_f32.to_radians()),
            n(0.0),
            n(side * 0.08),
            n(-28.0_f32.to_radians()),
        ])
    };
    // Keep the legacy scale for the preserved body/leg/passenger references. Arm contacts need
    // the unrounded scale so their exported poses land on the steering rim in Studio too.
    format!(
        "{{\"root\":{},\"passengerRoot\":{},\"scale\":{},\"armScale\":{},\"headScale\":{},\"legScale\":{},\"arms\":{},\"slimArms\":{},\"passengerArms\":{},\"grips\":{},\"legs\":{},\"feet\":{},\"passengerLegs\":{},\"passengerFeet\":{}}}",
        vec([model::SEAT_X, model::AVATAR_ROOT_Y, model::DRIVER_SEAT_Z]),
        vec([
            -model::SEAT_X,
            model::AVATAR_ROOT_Y,
            model::PASSENGER_SEAT_Z
        ]),
        n(model::AVATAR_SCALE / 16.0),
        precise(model::AVATAR_SCALE / 16.0),
        n(model::AVATAR_HEAD_SCALE_Y),
        n(model::AVATAR_LEG_SCALE),
        array(arms),
        array(slim_arms),
        array([passenger_arm(-1.0), passenger_arm(1.0)]),
        array(grips),
        array(legs),
        array(feet),
        array([passenger_leg(true), passenger_leg(false)]),
        array([
            vec(model::avatar::foot(false, true, 0.0)),
            vec(model::avatar::foot(false, false, 0.0))
        ])
    )
}
fn json_part(p: &Part, offset: V, normal_offset: V, normals: &NormalMap) -> String {
    let faces = p
        .faces
        .iter()
        .map(|f| {
            let smooth = if f.reference.is_some() || smoothing_group(f.material).is_some() {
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
            let uv = if let Some(reference) = f.reference {
                format!(
                    "[{}]",
                    (0..4)
                        .map(|i| format!("[{},{}]", n(reference.uv(i)[0]), n(reference.uv(i)[1])))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            } else {
                format!(
                    "[{}]",
                    f.uv.iter().map(|v| n(*v)).collect::<Vec<_>>().join(",")
                )
            };
            format!(
                "[\"{}\",{},{},{},{},{}{}]",
                f.material.name(),
                vec(model::add(f.points[0], offset)),
                vec(model::add(f.points[1], offset)),
                vec(model::add(f.points[2], offset)),
                vec(model::add(f.points[3], offset)),
                uv,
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
        .copied()
        .chain((0..model::reference::MATERIAL_COUNT as u8).map(Material::Reference))
        .map(|m| {
            let color = format!("#{:06X}", m.tint());
            let texture = if matches!(m, Material::Reference(_)) {
                "\"huracan.png\"".to_owned()
            } else {
                m.sprite()
                    .map(|s| s.rsplit('/').next().unwrap().to_owned())
                    .map(|s| format!("\"{s}.png\""))
                    .unwrap_or_else(|| "null".to_owned())
            };
            format!(
                "{{\"name\":\"{}\",\"color\":\"{}\",\"texture\":{},\"emissive\":{},\"translucent\":{},\"alpha\":{},\"shine\":{}}}",
                m.name(), color, texture, m.unlit(), m.translucent(), n(m.alpha()), n(m.shine())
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
    let mut out = String::from(
        "# VehicleUke 0.2.7 — Huracan EVO reference mesh; +Z front, +Y up\nmtllib car.mtl\n",
    );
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
    let mut uvs = Vec::new();
    let mut uv_ids = HashMap::<[i32; 2], usize>::new();
    let mut uv_index = |uv: [f32; 2]| {
        let key = uv.map(|v| (v * 100_000.0).round() as i32);
        if let Some(&id) = uv_ids.get(&key) {
            return id;
        }
        uvs.push(uv);
        let id = uvs.len();
        uv_ids.insert(key, id);
        id
    };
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
            let uv = if let Some(reference) = f.reference {
                [0, 1, 2, 3].map(|i| [reference.uv(i)[0], 1.0 - reference.uv(i)[1]])
            } else {
                [
                    [f.uv[0] / 16.0, 1.0 - f.uv[1] / 16.0],
                    [f.uv[0] / 16.0, 1.0 - f.uv[3] / 16.0],
                    [f.uv[2] / 16.0, 1.0 - f.uv[3] / 16.0],
                    [f.uv[2] / 16.0, 1.0 - f.uv[1] / 16.0],
                ]
            };
            let us = uv.map(&mut uv_index);
            let [a, b, c, d] = ids;
            let [na, nb, nc, nd] = ns;
            let [ua, ub, uc, ud] = us;
            if a == d {
                faces.push(format!("f {a}/{ua}/{na} {b}/{ub}/{nb} {c}/{uc}/{nc}"));
            } else {
                faces.push(format!(
                    "f {a}/{ua}/{na} {b}/{ub}/{nb} {c}/{uc}/{nc} {d}/{ud}/{nd}"
                ));
            }
        }
    }
    for p in points {
        out.push_str(&format!("v {} {} {}\n", n(p[0]), n(p[1]), n(p[2])));
    }
    for p in uvs {
        out.push_str(&format!("vt {} {}\n", n(p[0]), n(p[1])));
    }
    for p in normals {
        out.push_str(&format!("vn {} {} {}\n", n(p[0]), n(p[1]), n(p[2])));
    }
    out.push_str(&faces.join("\n"));
    out.push('\n');
    out
}

fn mtl() -> String {
    let mut out = String::from("# VehicleUke 0.2.7 materials; Huracan EVO CC BY 4.0 atlas\n");
    let rgb = |c: u32| {
        [
            ((c >> 16) & 255) as f32 / 255.0,
            ((c >> 8) & 255) as f32 / 255.0,
            (c & 255) as f32 / 255.0,
        ]
    };
    for m in Material::ALL
        .into_iter()
        .chain((0..model::reference::MATERIAL_COUNT as u8).map(Material::Reference))
    {
        let color = rgb(m.tint());
        let reference = matches!(m, Material::Reference(_));
        let specular = if reference {
            m.shine()
        } else if matches!(
            m,
            Material::Paint | Material::PaintLight | Material::PaintDark
        ) {
            0.35
        } else {
            0.08
        };
        let ns = if reference && m.shine() > 0.0 {
            64
        } else if matches!(
            m,
            Material::Paint | Material::PaintLight | Material::PaintDark
        ) {
            64
        } else if matches!(m, Material::Rim | Material::Hub | Material::Metal) {
            90
        } else {
            12
        };
        out.push_str(&format!(
            "newmtl {}\nKd {} {} {}\nKa 0.12 0.12 0.12\nKs {} {} {}\nNs {}\nd {}\nillum 2\n",
            m.name(),
            n(color[0]),
            n(color[1]),
            n(color[2]),
            n(specular),
            n(
                if reference
                    || !matches!(
                        m,
                        Material::Paint | Material::PaintLight | Material::PaintDark
                    )
                {
                    specular
                } else {
                    0.15
                }
            ),
            n(
                if reference
                    || !matches!(
                        m,
                        Material::Paint | Material::PaintLight | Material::PaintDark
                    )
                {
                    specular
                } else {
                    0.15
                }
            ),
            ns,
            n(m.alpha())
        ));
        if reference {
            out.push_str("map_Kd textures/huracan.png\n");
            if m.cutout() {
                out.push_str("map_d textures/huracan.png\n");
            }
        } else if let Some(s) = m.sprite() {
            out.push_str(&format!(
                "map_Kd textures/{}.png\n",
                s.rsplit('/').next().unwrap()
            ));
        }
        if m.unlit() {
            let emission = if reference { rgb(m.fallback()) } else { color };
            out.push_str(&format!(
                "Ke {} {} {}\n",
                n(emission[0] * 0.45),
                n(emission[1] * 0.45),
                n(emission[2] * 0.45)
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
