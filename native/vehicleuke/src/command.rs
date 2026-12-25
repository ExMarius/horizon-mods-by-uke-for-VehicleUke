use crate::{model, physics, state, vehicle};
use mod_api::{
    Command, CommandArgumentValue, CommandInvocation, CommandSource, EntityRef, EntitySpawn,
    LevelRef, PlayerRef, ServerHost, SpawnBody, Text,
};

const USAGES: &[&str] = &[
    "vehicle",
    "vehicle help",
    "vehicle spawn [model:word]",
    "vehicle select [model:word]",
    "vehicle remove",
    "vehicle list",
    "vehicle cars",
];

pub fn register(commands: &mut Vec<Command>) {
    for usage in USAGES {
        commands.push(Command::new(usage).alias("car").alias("vehicleuke"));
    }
}

fn text(host: &mut dyn ServerHost, source: &CommandSource, line: impl Into<String>) {
    let line = Text::literal(line.into());
    if let CommandSource::Player { player, .. } = source {
        let _ = player.tell(host, line);
    } else {
        let _ = host.commands().feedback(line);
    }
}

fn actor(source: &CommandSource, invocation: &CommandInvocation) -> Option<PlayerRef> {
    match source {
        CommandSource::Player { player, .. } => Some(invocation.player().unwrap_or(*player)),
        _ => invocation.player(),
    }
}

fn find(
    host: &dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    at: [f64; 3],
    unoccupied_only: bool,
) -> Option<EntityRef> {
    level
        .all_entities(host)?
        .into_iter()
        .filter(|entity| vehicle::is_car(host, *entity))
        .filter(|entity| vehicle::owner(host, *entity) == Some(player.uuid()))
        .filter(|entity| !unoccupied_only || entity.is_vehicle(host) == Some(false))
        .filter_map(|entity| {
            entity
                .position(host)
                .map(|position| (physics::distance_squared(at, position), entity))
        })
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, entity)| entity)
}

fn requested_model(invocation: &CommandInvocation) -> Result<Option<u8>, String> {
    match invocation.argument("model") {
        None => Ok(None),
        Some(CommandArgumentValue::String(name)) => model::catalog::by_name(name)
            .map(|car| Some(car.id))
            .ok_or_else(|| {
                format!("VehicleUke: model necunoscut „{name}”. Rulează /vehicle cars.")
            }),
        _ => Err("VehicleUke: argumentul model trebuie să fie un slug sau un ID.".into()),
    }
}

fn spawn(host: &mut dyn ServerHost, player: PlayerRef, at: [f64; 3], yaw: f32, model: u8) -> bool {
    let car = state::CarState {
        owner: Some(player.uuid()),
        model,
        motion: physics::Motion {
            yaw: physics::wrap_yaw(f64::from(yaw)),
            ..Default::default()
        },
        ..Default::default()
    };
    spawn_state(host, player, at, yaw, car).is_some()
}

pub(crate) fn spawn_state(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    at: [f64; 3],
    yaw: f32,
    mut car: state::CarState,
) -> Option<EntityRef> {
    if !yaw.is_finite() || !car.motion.yaw.is_finite() {
        return None;
    }
    let level = player.level(host)?;
    let radians = f64::from(yaw).to_radians();
    let pos = [
        at[0] - radians.sin() * 3.0,
        at[1] + 0.05,
        at[2] + radians.cos() * 3.0,
    ];
    car.motion.yaw = physics::wrap_yaw(f64::from(car.motion.yaw));
    // The catalog converter keeps every generic mesh inside this conservative envelope.
    // Using the same extents here and in the game-side bounds mixin also preserves old saves.
    let [x, z] = crate::model::collision_extents(car.motion.yaw).map(f64::from);
    let bounds = [
        pos[0] - x,
        pos[1] + 0.01,
        pos[2] - z,
        pos[0] + x,
        pos[1] + f64::from(crate::model::COLLISION_Y),
        pos[2] + z,
    ];
    if level
        .collision_boxes(host, bounds)
        .is_none_or(|boxes| !boxes.is_empty())
    {
        return None;
    }
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([car.motion.yaw, 0.0]);
    let entity = level.spawn_entity(host, state::CAR, pos, &spawn)?;
    if state::CAR_STATE
        .set(host, mod_api::Holder::Entity(entity.id()), car)
        .is_err()
    {
        let _ = entity.discard(host);
        return None;
    }
    let _ = entity.set_render_bounding_box(
        host,
        Some(crate::model::RENDER_BOUNDS.map(|corner| corner.map(f64::from))),
    );
    Some(entity)
}

pub fn run(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    invocation: &CommandInvocation,
) -> bool {
    let words: Vec<&str> = invocation.literals.iter().map(String::as_str).collect();
    if !matches!(words.as_slice(), ["vehicle" | "car" | "vehicleuke", ..]) {
        return false;
    }
    let sub = words.get(1).copied().unwrap_or("help");
    if !matches!(
        sub,
        "help" | "spawn" | "select" | "remove" | "list" | "cars"
    ) {
        return false;
    }
    if sub == "help" {
        text(
            host,
            source,
            "VehicleUke: /vehicle spawn [model] | /vehicle select [model] | /vehicle cars | /vehicle remove | /vehicle list. Modelul implicit este Huracán. Click dreapta pentru a urca; W/A/S/D conduc, Space frânează, Sprint accelerează, Shift coboară. Shift + click dreapta pe mașina goală o ridică; click dreapta cu obiectul o așează.",
        );
        return true;
    }
    let Some(player) = actor(source, invocation) else {
        text(
            host,
            source,
            "VehicleUke: această comandă trebuie rulată de un jucător.",
        );
        return true;
    };
    let Some(level) = invocation
        .dimension
        .id(host)
        .and_then(|dimension| host.level(&dimension))
    else {
        text(host, source, "VehicleUke: nivelul nu este disponibil.");
        return true;
    };
    match sub {
        "spawn" => {
            let selected = match requested_model(invocation) {
                Ok(selected) => selected.unwrap_or(0),
                Err(message) => {
                    text(host, source, message);
                    return true;
                }
            };
            if spawn(
                host,
                player,
                invocation.position,
                invocation.rotation[0],
                selected,
            ) {
                let name = model::catalog::car(selected).map_or("Huracán", |car| car.name);
                text(
                    host,
                    source,
                    format!("VehicleUke: {name} a fost creată. Click dreapta pentru a urca."),
                );
            } else {
                text(
                    host,
                    source,
                    "VehicleUke: nu am putut crea mașina aici. Alege un loc liber și un chunk încărcat.",
                );
            }
        }
        "cars" => {
            let cars = model::catalog::CARS
                .iter()
                .map(|car| format!("{}: {}", car.id, car.slug))
                .collect::<Vec<_>>()
                .join(" | ");
            text(host, source, format!("VehicleUke: 25 modele — {cars}"));
        }
        "select" => {
            let requested = match requested_model(invocation) {
                Ok(selected) => selected,
                Err(message) => {
                    text(host, source, message);
                    return true;
                }
            };
            let Some(entity) = find(host, level, player, invocation.position, true) else {
                text(
                    host,
                    source,
                    "VehicleUke: nu ai nicio mașină în acest nivel.",
                );
                return true;
            };
            if entity.is_vehicle(host) == Some(true) {
                text(
                    host,
                    source,
                    "VehicleUke: coboară mai întâi pentru a schimba modelul.",
                );
                return true;
            }
            let Some(mut car_state) = vehicle::car_state(host, entity) else {
                text(
                    host,
                    source,
                    "VehicleUke: starea mașinii nu este disponibilă.",
                );
                return true;
            };
            let next = ((usize::from(car_state.model) + 1) % model::catalog::CAR_COUNT) as u8;
            car_state.model = requested.unwrap_or(next);
            let selected_model = car_state.model;
            if state::CAR_STATE
                .set(host, mod_api::Holder::Entity(entity.id()), car_state)
                .is_err()
            {
                text(host, source, "VehicleUke: modelul nu a putut fi salvat.");
                return true;
            }
            let name = model::catalog::car(selected_model).map_or("Huracán", |car| car.name);
            text(
                host,
                source,
                format!("VehicleUke: model selectat — {name}."),
            );
        }
        "remove" => {
            if let Some(entity) = find(host, level, player, invocation.position, false) {
                if physics::distance_squared(
                    invocation.position,
                    entity.position(host).unwrap_or(invocation.position),
                ) > 16.0
                {
                    text(
                        host,
                        source,
                        "VehicleUke: apropie-te de mașina ta (maximum 4 blocuri).",
                    );
                } else if entity.discard(host) {
                    text(host, source, "VehicleUke: mașina a fost eliminată.");
                } else {
                    text(
                        host,
                        source,
                        "VehicleUke: mașina nu poate fi eliminată acum.",
                    );
                }
            } else {
                text(
                    host,
                    source,
                    "VehicleUke: nu ai nicio mașină în acest nivel.",
                );
            }
        }
        "list" => {
            let owned = vehicle::owned(host, level, player.uuid());
            if owned.is_empty() {
                text(
                    host,
                    source,
                    "VehicleUke: nu ai nicio mașină încărcată în acest nivel.",
                );
            } else {
                let places = owned
                    .iter()
                    .filter_map(|entity| entity.position(host))
                    .map(|p| format!("{}, {}, {}", p[0].floor(), p[1].floor(), p[2].floor()))
                    .collect::<Vec<_>>()
                    .join(" | ");
                text(
                    host,
                    source,
                    format!("VehicleUke: {} mașină/mașini — {places}", owned.len()),
                );
            }
        }
        _ => unreachable!(),
    }
    true
}
