//! VehicleUke's Huracán EVO reference mesh. Coordinates are blocks in Horizon's entity
//! frame: origin at ground centre, +X east/left, +Y up, +Z south/front. The native
//! renderer and the OBJ/preview exporter consume the same optimized, attributed mesh.
// Legacy helpers are retained for collision, standalone tools and older model tests.
#![allow(dead_code)]
#[path = "model/arm_ik.rs"]
pub mod arm_ik;
#[path = "model/avatar.rs"]
pub mod avatar;
#[path = "model/catalog.rs"]
pub mod catalog;
#[path = "model/collision.rs"]
mod collision;
#[path = "model/exterior.rs"]
mod exterior;
#[path = "model/interior.rs"]
mod interior;
#[path = "model/reference.rs"]
pub mod reference;
#[path = "model/surface.rs"]
mod surface;
#[path = "model/wheels.rs"]
mod wheels;

use std::{f32::consts::PI, sync::LazyLock};

pub type V = [f32; 3];
pub const TAU: f32 = 2.0 * PI;
pub const FULL_UV: [f32; 4] = [0.0, 0.0, 16.0, 16.0];

// The reference is uniformly scaled to 5.16 blocks (the real 4.52 m car plus a
// 14% Horizon fit). Wheel pivots and the asymmetric wheelbase come from the source.
pub const REFERENCE_SCALE: f32 = 0.29;
pub const WHEEL_X: f32 = 0.9396;
pub const WHEEL_FRONT_Z: f32 = 1.34792;
pub const WHEEL_REAR_Z: f32 = -1.66141;
pub const WHEEL_Z: f32 = WHEEL_FRONT_Z;
pub const WHEEL_Y: f32 = 0.40803;
pub const WHEEL_REAR_Y: f32 = 0.40803;
pub const WHEEL_SCALE: f32 = 1.0;
pub const WHEEL_RADIUS: f32 = 0.3886;
pub const WHEEL_REAR_RADIUS: f32 = 0.4080;
pub const WHEEL_HALF_WIDTH: f32 = 0.16;
pub const WHEEL_RIM_OUTER: f32 = 0.24;
pub const WHEEL_SEGMENTS: usize = 32;
pub const STEER_ANGLE: f32 = 28.0;
pub const WHEEL_CENTER_X: f32 = WHEEL_X;
pub const WHEEL_CENTER_Z: f32 = WHEEL_FRONT_Z;
pub const BODY_X_SCALE: f32 = 1.0;
pub const BODY_Y_SCALE: f32 = 1.0;
pub const BODY_Z_SCALE: f32 = 1.0;
pub const BODY_HALF: f32 = 1.10;
pub const BODY_FRONT: f32 = 2.58;
pub const BODY_REAR: f32 = -2.58;
pub const FLOOR_Y: f32 = 0.18;
pub const ARCH_INNER: f32 = 0.42;
pub const ARCH_OUTER: f32 = 0.46;
pub const ARCH_X_IN: f32 = 0.75;
pub const ARCH_X_OUT: f32 = 1.10;
pub const ARCH_SEGMENTS: usize = 24;
// Horizon subtracts 0.6 from the attachment. The physical hip is on the source cushion;
// the head remains below the real roof while the hands and feet use the same IK as native.
pub const AVATAR_SEAT_OFFSET: f32 = 0.60;
pub const AVATAR_SCALE: f32 = 0.75;
pub const AVATAR_HEAD_SCALE_Y: f32 = 0.82;
// Keep the torso compact in the cockpit while letting the legs reach the reference pedals.
pub const AVATAR_LEG_SCALE: f32 = 1.25;
pub const HORIZON_AVATAR_SCALE: f32 = 0.9375;
pub const AVATAR_ROOT_SCALE: f32 = AVATAR_SCALE / HORIZON_AVATAR_SCALE;
pub const DRIVER_ATTACHMENT_Y: f32 = 0.75;
pub const AVATAR_ROOT_Y: f32 = 0.87;
pub const AVATAR_HIP_Y: f32 = AVATAR_ROOT_Y - 12.0 * AVATAR_SCALE / 16.0;
pub const AVATAR_ROOT_OFFSET_Y: f32 = (HORIZON_AVATAR_SCALE * 0.75 + AVATAR_SCALE * (1.501 - 0.75)
    - (AVATAR_ROOT_Y - (DRIVER_ATTACHMENT_Y - AVATAR_SEAT_OFFSET)))
    * 16.0
    / HORIZON_AVATAR_SCALE;
pub const AVATAR_EYE_Y: f32 = AVATAR_ROOT_Y + 4.5 * AVATAR_SCALE / 16.0 * AVATAR_HEAD_SCALE_Y;
pub const SEAT_X_AUTHORED: f32 = 0.44;
// The reference cushion is centred behind the front edge (z = +0.38); the avatar's
// back should sit in the seat, not on that edge. The native seat mixins mirror this value.
pub const SEAT_Z_AUTHORED: f32 = 0.15;
pub const SEAT_X: f32 = SEAT_X_AUTHORED;
pub const SEAT_Z: f32 = SEAT_Z_AUTHORED;
// Both rider roots move rearward; the driver gets the additional clearance needed at the wheel.
pub const DRIVER_SEAT_Z: f32 = SEAT_Z - 0.15;
pub const PASSENGER_SEAT_Z: f32 = SEAT_Z - 0.05;
pub const SEAT_TOP: f32 = 0.3075;
pub const DASHBOARD_SHIFT: f32 = 0.0;
pub const STEERING_CENTER: V = [0.417, 0.80, 0.37];
pub const STEERING_GRIP_RADIUS: f32 = 0.16;
pub const STEERING_WHEEL_ANGLE: f32 = 25.0;
pub const STEERING_AXIS: V = [0.0, -0.287, 0.958];
pub const PEDAL_ANGLE: f32 = 12.0;
pub const PEDAL_BRAKE_X: f32 = 0.39;
pub const PEDAL_THROTTLE_X: f32 = 0.22;
pub const PEDAL_CLUTCH_X: f32 = 0.58;
// Legacy authored helpers are retained for collision/tool compatibility; they are not rendered.
pub const WHEEL_Y_AUTHORED: f32 = WHEEL_Y;
pub const STEERING_X_AUTHORED: f32 = SEAT_X;
pub const STEERING_Y_AUTHORED: f32 = STEERING_CENTER[1];
pub const STEERING_Z_AUTHORED: f32 = STEERING_CENTER[2];
pub const STEERING_GRIP_RADIUS_AUTHORED: f32 = STEERING_GRIP_RADIUS;
pub const PEDAL_PIVOT_Y_AUTHORED: f32 = 0.35;
pub const PEDAL_PIVOT_Z_AUTHORED: f32 = 0.82;
pub const PEDAL_CLUTCH_Z_AUTHORED: f32 = 0.90;
pub const PEDAL_CLUTCH_X_AUTHORED: f32 = PEDAL_CLUTCH_X;
pub const PEDAL_BRAKE_X_AUTHORED: f32 = PEDAL_BRAKE_X;
pub const PEDAL_THROTTLE_X_AUTHORED: f32 = PEDAL_THROTTLE_X;
// Physics and culling are independent from the visual body and passenger attachment.
pub const COLLISION_X: f32 = 1.38;
pub const COLLISION_Z: f32 = 2.60;
pub const COLLISION_Y: f32 = 1.65;
pub const RENDER_BOUNDS: [[f32; 3]; 2] = [[-2.95, 0.0, -2.95], [2.95, 1.80, 2.95]];

/// Signed rotation of the visible wheel. Positive steering is left in Horizon; the imported
/// wheel's axis points towards the dashboard, so the visual rotation is negative. Physics and
/// the front-wheel steering angle deliberately do not use this helper.
pub fn steering_wheel_angle(steering: f32) -> f32 {
    let steering = if steering.is_finite() {
        steering.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    -steering * STEERING_WHEEL_ANGLE
}

/// The two hand contacts on the rotating rim, in car coordinates. This is the same signed
/// rotation as the renderer and the Studio preview, around the imported mesh's pivot and axis.
pub fn steering_grip(steering: f32, side: f32) -> V {
    let x = if side < 0.0 {
        -STEERING_GRIP_RADIUS
    } else {
        STEERING_GRIP_RADIUS
    };
    let steering = if steering.is_finite() {
        steering.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let (sin, cos) = steering_wheel_angle(steering).to_radians().sin_cos();
    [
        STEERING_CENTER[0] + x * cos,
        STEERING_CENTER[1] + STEERING_AXIS[2] * x * sin,
        STEERING_CENTER[2] - STEERING_AXIS[1] * x * sin,
    ]
}

/// Floor hinge of the brake or throttle. The upper pedal tilts forward when pressed.
pub fn pedal_pivot(throttle: bool) -> V {
    if throttle {
        [PEDAL_THROTTLE_X, 0.25, 0.82]
    } else {
        [PEDAL_BRAKE_X, 0.35, 0.82]
    }
}

/// The separate pedal meshes use the same interpolated input as the driver's right foot.
pub fn pedal_angle(throttle: bool, pedal: f32) -> f32 {
    let pedal = if pedal.is_finite() {
        pedal.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let press = if throttle {
        pedal.max(0.0)
    } else {
        (-pedal).max(0.0)
    };
    press * PEDAL_ANGLE
}

/// Contact on the pedal tread, rotated with the physical pedal rather than fixed in space.
pub fn pedal_contact(throttle: bool, pedal: f32) -> V {
    let pivot = pedal_pivot(throttle);
    let y = (if throttle { 0.40 } else { 0.43 }) - pivot[1];
    let z = 0.91 - pivot[2];
    let (sin, cos) = pedal_angle(throttle, pedal).to_radians().sin_cos();
    [
        pivot[0],
        pivot[1] + y * cos - z * sin,
        pivot[2] + y * sin + z * cos,
    ]
}

pub fn clutch_contact() -> V {
    [PEDAL_CLUTCH_X, 0.38, 0.90]
}

pub fn passenger_foot(right: bool) -> V {
    [-SEAT_X + if right { -0.095 } else { 0.095 }, 0.28, 0.75]
}

/// Half-extents of the world-aligned box for the rotated car, matching the native bounds mixin.
pub fn collision_extents(yaw: f32) -> [f32; 2] {
    let radians = if yaw.is_finite() {
        yaw.to_radians()
    } else {
        0.0
    };
    let (sin, cos) = (radians.sin().abs(), radians.cos().abs());
    [
        COLLISION_X * cos + COLLISION_Z * sin,
        COLLISION_X * sin + COLLISION_Z * cos,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    Paint,
    PaintLight,
    PaintDark,
    Trim,
    Bumper,
    Arch,
    Underbody,
    Tire,
    Tread,
    Rim,
    RimDark,
    Hub,
    Brake,
    Caliper,
    Seat,
    SeatBolster,
    SeatBase,
    Carpet,
    Dashboard,
    Console,
    Steering,
    Accent,
    Screen,
    ScreenGlow,
    Metal,
    MetalDark,
    LampHousing,
    Headlight,
    Drl,
    Tail,
    Indicator,
    PlateBase,
    Plate,
    GaugeFace,
    GaugeSpeed,
    GaugeTach,
    GaugeFuel,
    GaugeNeedle,
    WarningRed,
    WarningAmber,
    WarningGreen,
    Collision,
    Reference(u8),
    /// Generic catalog model and material index. Huracán keeps `Reference`.
    Catalog(u8, u16),
}

impl Material {
    pub const ALL: [Self; 42] = [
        Self::Paint,
        Self::PaintLight,
        Self::PaintDark,
        Self::Trim,
        Self::Bumper,
        Self::Arch,
        Self::Underbody,
        Self::Tire,
        Self::Tread,
        Self::Rim,
        Self::RimDark,
        Self::Hub,
        Self::Brake,
        Self::Caliper,
        Self::Seat,
        Self::SeatBolster,
        Self::SeatBase,
        Self::Carpet,
        Self::Dashboard,
        Self::Console,
        Self::Steering,
        Self::Accent,
        Self::Screen,
        Self::ScreenGlow,
        Self::Metal,
        Self::MetalDark,
        Self::LampHousing,
        Self::Headlight,
        Self::Drl,
        Self::Tail,
        Self::Indicator,
        Self::PlateBase,
        Self::Plate,
        Self::GaugeFace,
        Self::GaugeSpeed,
        Self::GaugeTach,
        Self::GaugeFuel,
        Self::GaugeNeedle,
        Self::WarningRed,
        Self::WarningAmber,
        Self::WarningGreen,
        Self::Collision,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Paint => "paint_red",
            Self::PaintLight => "paint_highlight",
            Self::PaintDark => "paint_shadow",
            Self::Trim => "trim",
            Self::Bumper => "bumper",
            Self::Arch => "arch_liner",
            Self::Underbody => "underbody",
            Self::Tire => "tire",
            Self::Tread => "tread",
            Self::Rim => "rim_silver",
            Self::RimDark => "rim_dark",
            Self::Hub => "hub",
            Self::Brake => "brake_disc",
            Self::Caliper => "brake_caliper",
            Self::Seat => "upholstery",
            Self::SeatBolster => "seat_bolster",
            Self::SeatBase => "seat_base",
            Self::Carpet => "carpet",
            Self::Dashboard => "dashboard",
            Self::Console => "console",
            Self::Steering => "steering",
            Self::Accent => "cockpit_accent",
            Self::Screen => "cockpit_screen",
            Self::ScreenGlow => "cockpit_screen_glow",
            Self::Metal => "metal",
            Self::MetalDark => "metal_dark",
            Self::LampHousing => "lamp_housing",
            Self::Headlight => "headlight",
            Self::Drl => "drl",
            Self::Tail => "tail_light",
            Self::Indicator => "indicator",
            Self::PlateBase => "plate_base",
            Self::Plate => "plate",
            Self::GaugeFace => "gauge_face",
            Self::GaugeSpeed => "speedometer",
            Self::GaugeTach => "tachometer",
            Self::GaugeFuel => "fuel_gauge",
            Self::GaugeNeedle => "gauge_needle",
            Self::WarningRed => "warning_red",
            Self::WarningAmber => "warning_amber",
            Self::WarningGreen => "warning_green",
            Self::Collision => "collision",
            Self::Reference(index) => reference::material(index).name,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .map_or("catalog", |material| material.name),
        }
    }

    pub const fn sprite(self) -> Option<&'static str> {
        match self {
            Self::Paint | Self::PaintLight | Self::PaintDark => Some("vehicleuke:gui/car/paint"),
            Self::Tire | Self::Tread => Some("vehicleuke:gui/car/tire"),
            Self::Rim | Self::Hub | Self::Metal => Some("vehicleuke:gui/car/metal"),
            Self::Seat | Self::SeatBolster => Some("vehicleuke:gui/car/upholstery"),
            Self::Carpet => Some("vehicleuke:gui/car/carpet"),
            Self::Dashboard => Some("vehicleuke:gui/car/dashboard"),
            Self::Headlight | Self::Drl | Self::Tail | Self::Indicator => {
                Some("vehicleuke:gui/car/lamp")
            }
            Self::Plate => Some("vehicleuke:gui/car/plate"),
            Self::GaugeSpeed => Some("vehicleuke:gui/car/gauge_speed"),
            Self::GaugeTach => Some("vehicleuke:gui/car/gauge_tach"),
            Self::GaugeFuel => Some("vehicleuke:gui/car/gauge_fuel"),
            _ => None,
        }
    }

    pub const fn tint(self) -> u32 {
        match self {
            Self::Paint => 0xD51F2D,
            Self::PaintLight => 0xEF3540,
            Self::PaintDark => 0xA91321,
            Self::Trim => 0x192028,
            Self::Bumper => 0x242D34,
            Self::Arch => 0x11171D,
            Self::Underbody => 0x151A20,
            Self::Tire => 0x14171B,
            Self::Tread => 0x30343A,
            Self::Rim => 0xAAB5BD,
            Self::RimDark => 0x58646F,
            Self::Hub => 0xD4DCE1,
            Self::Brake => 0x6F7A82,
            Self::Caliper => 0xC42832,
            Self::Seat => 0x2D3741,
            Self::SeatBolster => 0x485662,
            Self::SeatBase => 0x1A232B,
            Self::Carpet => 0x28333D,
            Self::Dashboard => 0x303B45,
            Self::Console => 0x222D36,
            Self::Steering => 0x151C23,
            Self::Accent => 0xDC4856,
            Self::Screen => 0x132A36,
            Self::ScreenGlow => 0x62D8D0,
            Self::Metal => 0xAEB8BF,
            Self::MetalDark => 0x4B5863,
            Self::LampHousing => 0x242A31,
            Self::Headlight => 0xF4F7F4,
            Self::Drl => 0xE8F3F4,
            Self::Tail => 0xF02D2B,
            Self::Indicator => 0xFFAD3D,
            Self::PlateBase => 0xDCE4E6,
            Self::Plate => 0xFFFFFF,
            Self::GaugeFace => 0x37424B,
            Self::GaugeSpeed | Self::GaugeTach | Self::GaugeFuel => 0xFFFFFF,
            Self::GaugeNeedle => 0xEF4545,
            Self::WarningRed => 0xF24646,
            Self::WarningAmber => 0xFFAF42,
            Self::WarningGreen => 0x65D784,
            Self::Collision => 0x56E1AC,
            Self::Reference(_) | Self::Catalog(_, _) => 0xFFFFFF,
        }
    }

    pub fn fallback(self) -> u32 {
        match self {
            Self::Plate => 0xDCE4E6,
            Self::GaugeSpeed | Self::GaugeTach | Self::GaugeFuel => 0x37424B,
            Self::Reference(index) => reference::material(index).fallback,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .map_or(0xFFFFFF, |material| material.fallback),
            _ => self.tint(),
        }
    }

    pub fn unlit(self) -> bool {
        match self {
            Self::Reference(index) => reference::material(index).emissive,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .is_some_and(|material| material.emissive),
            _ => matches!(
                self,
                Self::Headlight
                    | Self::Drl
                    | Self::Tail
                    | Self::Indicator
                    | Self::WarningRed
                    | Self::WarningAmber
                    | Self::WarningGreen
                    | Self::ScreenGlow
            ),
        }
    }

    pub const fn reference(index: u8) -> Self {
        Self::Reference(index)
    }

    pub fn translucent(self) -> bool {
        match self {
            Self::Reference(index) => reference::material(index).translucent,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .is_some_and(|material| material.translucent),
            _ => false,
        }
    }

    pub fn alpha(self) -> f32 {
        match self {
            Self::Reference(index) => reference::material(index).alpha,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .map_or(1.0, |material| material.alpha),
            _ => 1.0,
        }
    }

    pub fn cutout(self) -> bool {
        match self {
            Self::Reference(index) => reference::material(index).cutout,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .is_some_and(|material| material.cutout),
            _ => false,
        }
    }

    pub fn shine(self) -> f32 {
        match self {
            Self::Reference(index) => reference::material(index).shine,
            Self::Catalog(model, index) => catalog::car(model)
                .and_then(|car| car.material(index))
                .map_or(0.0, |material| material.shine),
            Self::Paint | Self::PaintLight | Self::PaintDark => 0.20,
            Self::Rim | Self::Hub | Self::Metal => 0.22,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ReferenceFace {
    pub uv: [[u16; 2]; 3],
    pub normals: [[i8; 3]; 3],
}

impl ReferenceFace {
    pub fn uv(self, corner: usize) -> [f32; 2] {
        let index = if corner == 3 { 0 } else { corner.min(2) };
        self.uv[index].map(|v| v as f32 / 65535.0)
    }

    pub fn normal(self, corner: usize) -> V {
        let index = if corner == 3 { 0 } else { corner.min(2) };
        normalize(self.normals[index].map(|v| v as f32 / 127.0))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub points: [V; 4],
    pub material: Material,
    pub uv: [f32; 4],
    pub reference: Option<ReferenceFace>,
}

impl Face {
    pub fn normal(self) -> V {
        let [a, b, c, d] = self.points;
        for n in [
            cross(sub(b, a), sub(c, a)),
            cross(sub(c, a), sub(d, a)),
            cross(sub(c, b), sub(d, b)),
            cross(sub(d, a), sub(b, a)),
        ] {
            if length(n) > 1e-10 {
                return normalize(n);
            }
        }
        [0.0; 3]
    }

    pub fn area(self) -> f32 {
        let [a, b, c, d] = self.points;
        (length(cross(sub(b, a), sub(c, a))) + length(cross(sub(c, a), sub(d, a)))) * 0.5
    }
}

#[derive(Clone, Debug)]
pub struct Part {
    pub name: &'static str,
    pub faces: Vec<Face>,
    pub double_sided: bool,
}

impl Part {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            faces: Vec::new(),
            double_sided: false,
        }
    }
    pub fn face(&mut self, points: [V; 4], material: Material) {
        self.face_uv(points, material, FULL_UV);
    }
    pub fn face_uv(&mut self, points: [V; 4], material: Material, uv: [f32; 4]) {
        if points.into_iter().flatten().all(f32::is_finite)
            && (Face {
                points,
                material,
                uv,
                reference: None,
            })
            .area()
                > 1e-9
        {
            self.faces.push(Face {
                points,
                material,
                uv,
                reference: None,
            });
        }
    }
    pub fn add(&mut self, other: &Self) {
        self.faces.extend_from_slice(&other.faces);
    }
    pub fn fit_body(&mut self) {
        for face in &mut self.faces {
            for point in &mut face.points {
                point[0] *= BODY_X_SCALE;
                point[1] *= BODY_Y_SCALE;
                point[2] *= BODY_Z_SCALE;
            }
        }
    }
    pub fn mirrored(&self, name: &'static str) -> Self {
        let mut part = Self::new(name);
        part.double_sided = self.double_sided;
        for face in &self.faces {
            let mut points = face.points.map(|[x, y, z]| [-x, y, z]);
            points.reverse();
            part.face_uv(points, face.material, face.uv);
        }
        part
    }
}

#[derive(Clone, Debug)]
pub struct Wheel {
    pub name: &'static str,
    pub center: V,
    pub part: Part,
}
#[derive(Clone, Debug)]
pub struct Model {
    pub parts: Vec<Part>,
    pub wheels: Vec<Wheel>,
}

impl Model {
    pub fn face_count(&self) -> usize {
        self.parts
            .iter()
            .chain(self.wheels.iter().map(|w| &w.part))
            .map(|p| p.faces.len())
            .sum()
    }
    pub fn bounds(&self) -> [V; 2] {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for part in &self.parts {
            for face in &part.faces {
                for p in face.points {
                    for i in 0..3 {
                        lo[i] = lo[i].min(p[i]);
                        hi[i] = hi[i].max(p[i]);
                    }
                }
            }
        }
        for wheel in &self.wheels {
            for face in &wheel.part.faces {
                for p in face.points {
                    let p = add(p, wheel.center);
                    for i in 0..3 {
                        lo[i] = lo[i].min(p[i]);
                        hi[i] = hi[i].max(p[i]);
                    }
                }
            }
        }
        [lo, hi]
    }
}

pub fn model() -> &'static Model {
    catalog::car(0).expect("Huracán catalog entry").model()
}

pub fn collision() -> &'static Vec<Part> {
    static COLLISION: LazyLock<Vec<Part>> = LazyLock::new(collision::build);
    &COLLISION
}

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length(a: V) -> f32 {
    dot(a, a).sqrt()
}
pub fn normalize(a: V) -> V {
    let l = length(a);
    if l > 1e-10 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}
pub fn lerp(a: V, b: V, t: f32) -> V {
    add(a, scale(sub(b, a), t))
}
pub fn rotate_y(p: V, angle: f32) -> V {
    let (s, c) = angle.sin_cos();
    [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c]
}
pub fn rotate_x(p: V, angle: f32) -> V {
    let (s, c) = angle.sin_cos();
    [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]
}

pub fn box_at(part: &mut Part, min: V, max: V, material: Material) {
    let a = [min[0].min(max[0]), min[1].min(max[1]), min[2].min(max[2])];
    let b = [min[0].max(max[0]), min[1].max(max[1]), min[2].max(max[2])];
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    part.face(
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        material,
    );
    part.face(
        [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        material,
    );
    part.face(
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        material,
    );
    part.face(
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        material,
    );
    part.face(
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        material,
    );
    part.face(
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        material,
    );
}

pub fn footprint(min: V, max: V, c: f32) -> [V; 8] {
    let [x0, y, z0] = min;
    let [x1, _, z1] = max;
    [
        [x0 + c, y, z0],
        [x1 - c, y, z0],
        [x1, y, z0 + c],
        [x1, y, z1 - c],
        [x1 - c, y, z1],
        [x0 + c, y, z1],
        [x0, y, z1 - c],
        [x0, y, z0 + c],
    ]
}

pub fn fan(part: &mut Part, center: V, points: &[V], material: Material, reverse: bool) {
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        if reverse {
            part.face([center, b, a, center], material);
        } else {
            part.face([center, a, b, center], material);
        }
    }
}

pub fn bevel_box(part: &mut Part, min: V, max: V, c: f32, material: Material) {
    let bottom = footprint(min, max, c);
    let top = bottom.map(|[x, _, z]| [x, max[1], z]);
    for i in 0..8 {
        let j = (i + 1) % 8;
        part.face([bottom[i], top[i], top[j], bottom[j]], material);
    }
    fan(
        part,
        [(min[0] + max[0]) * 0.5, max[1], (min[2] + max[2]) * 0.5],
        &top,
        material,
        true,
    );
    fan(
        part,
        [(min[0] + max[0]) * 0.5, min[1], (min[2] + max[2]) * 0.5],
        &bottom,
        material,
        false,
    );
}

pub fn cylinder(part: &mut Part, a: V, b: V, radius: f32, segments: usize, material: Material) {
    let axis = normalize(sub(b, a));
    let u = normalize(cross(
        axis,
        if axis[1].abs() < 0.8 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        },
    ));
    let v = cross(axis, u);
    let ring = |center: V| {
        (0..segments)
            .map(|i| {
                let t = TAU * i as f32 / segments as f32;
                add(
                    center,
                    add(scale(u, radius * t.cos()), scale(v, radius * t.sin())),
                )
            })
            .collect::<Vec<_>>()
    };
    let aa = ring(a);
    let bb = ring(b);
    for i in 0..segments {
        let j = (i + 1) % segments;
        part.face([aa[i], aa[j], bb[j], bb[i]], material);
    }
    fan(part, b, &bb, material, false);
    fan(part, a, &aa, material, true);
}

pub fn ring(
    part: &mut Part,
    center: V,
    axis: V,
    u: V,
    inner: f32,
    outer: f32,
    depth: f32,
    segments: usize,
    material: Material,
) {
    let axis = normalize(axis);
    let u = normalize(u);
    let v = cross(axis, u);
    let point = |r: f32, d: f32, i: usize| {
        let t = TAU * i as f32 / segments as f32;
        add(
            add(center, scale(axis, d)),
            add(scale(u, r * t.cos()), scale(v, r * t.sin())),
        )
    };
    for i in 0..segments {
        let j = (i + 1) % segments;
        let ai = point(outer, -depth * 0.5, i);
        let aj = point(outer, -depth * 0.5, j);
        let bi = point(outer, depth * 0.5, i);
        let bj = point(outer, depth * 0.5, j);
        let ci = point(inner, -depth * 0.5, i);
        let cj = point(inner, -depth * 0.5, j);
        let di = point(inner, depth * 0.5, i);
        let dj = point(inner, depth * 0.5, j);
        part.face([ai, aj, bj, bi], material);
        part.face([ci, di, dj, cj], material);
        part.face([di, bi, bj, dj], material);
        part.face([ai, ci, cj, aj], material);
    }
}

pub fn band(
    part: &mut Part,
    center: V,
    axis: V,
    u: V,
    inner: f32,
    outer: f32,
    segments: usize,
    material: Material,
) {
    let axis = normalize(axis);
    let u = normalize(u);
    let v = cross(axis, u);
    let point = |r: f32, i: usize| {
        let t = TAU * i as f32 / segments as f32;
        add(center, add(scale(u, r * t.cos()), scale(v, r * t.sin())))
    };
    for i in 0..segments {
        let j = (i + 1) % segments;
        part.face(
            [
                point(inner, i),
                point(outer, i),
                point(outer, j),
                point(inner, j),
            ],
            material,
        );
    }
}

pub fn disk(
    part: &mut Part,
    center: V,
    axis: V,
    u: V,
    radius: f32,
    segments: usize,
    material: Material,
) {
    let axis = normalize(axis);
    let u = normalize(u);
    let v = cross(axis, u);
    for i in 0..segments {
        let a = TAU * i as f32 / segments as f32;
        let b = TAU * (i + 1) as f32 / segments as f32;
        let p = add(
            center,
            add(scale(u, radius * a.cos()), scale(v, radius * a.sin())),
        );
        let q = add(
            center,
            add(scale(u, radius * b.cos()), scale(v, radius * b.sin())),
        );
        part.face([center, p, q, center], material);
    }
}

pub fn plane(part: &mut Part, center: V, u: V, v: V, width: f32, height: f32, material: Material) {
    let a = add(add(center, scale(u, -width * 0.5)), scale(v, height * 0.5));
    let b = add(add(center, scale(u, -width * 0.5)), scale(v, -height * 0.5));
    let c = add(add(center, scale(u, width * 0.5)), scale(v, -height * 0.5));
    let d = add(add(center, scale(u, width * 0.5)), scale(v, height * 0.5));
    part.face([a, b, c, d], material);
}

pub fn beam(part: &mut Part, a: V, b: V, radius: f32, material: Material) {
    cylinder(part, a, b, radius, 6, material);
}

pub fn arch_point(side: f32, z: f32, angle: f32, radius: f32, x: f32) -> V {
    [
        side * x,
        WHEEL_Y + radius * angle.sin(),
        z + radius * angle.cos(),
    ]
}

#[cfg(test)]
#[path = "model/tests.rs"]
mod tests;
