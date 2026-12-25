use crate::physics::Motion;
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Tag};

pub const CAR: &str = "vehicleuke:car";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarState {
    pub owner: Option<u128>,
    pub driver: Option<u128>,
    pub passenger: Option<u128>,
    /// Catalog index; zero is the original Huracán and is also the legacy default.
    pub model: u8,
    pub motion: Motion,
    pub previous_steering: f32,
    pub pedal: f32,
    pub previous_pedal: f32,
}

impl CarState {
    /// Keep a seated driver; the remaining passenger takes the wheel only when the driver leaves.
    pub fn reconcile(&mut self, riders: &[u128]) {
        let live = |uuid: u128| riders.contains(&uuid);
        self.driver = self.driver.filter(|uuid| live(*uuid));
        self.passenger = self
            .passenger
            .filter(|uuid| live(*uuid) && Some(*uuid) != self.driver);
        if self.driver.is_none() {
            self.driver = self.passenger.take().or_else(|| riders.first().copied());
        }
        if self.passenger.is_none() {
            self.passenger = riders
                .iter()
                .find(|&&uuid| Some(uuid) != self.driver)
                .copied();
        }
    }

    pub fn role(&self, uuid: u128) -> Option<bool> {
        if self.driver == Some(uuid) {
            Some(true)
        } else if self.passenger == Some(uuid) {
            Some(false)
        } else {
            None
        }
    }
}

pub static CAR_STATE: AttachmentType<CarState> = AttachmentType {
    namespace: "vehicleuke",
    name: "car",
    default: CarState::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: true,
};

pub(crate) fn encode(state: &CarState) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert("speed".into(), Tag::Double(state.motion.speed.to_bits()));
    out.insert(
        "vertical".into(),
        Tag::Double(state.motion.vertical.to_bits()),
    );
    out.insert("yaw".into(), Tag::Float(state.motion.yaw.to_bits()));
    out.insert(
        "steering".into(),
        Tag::Float(state.motion.steering.to_bits()),
    );
    out.insert(
        "previous_steering".into(),
        Tag::Float(state.previous_steering.to_bits()),
    );
    out.insert("pedal".into(), Tag::Float(state.pedal.to_bits()));
    out.insert(
        "previous_pedal".into(),
        Tag::Float(state.previous_pedal.to_bits()),
    );
    out.insert(
        "grounded".into(),
        Tag::Byte(i8::from(state.motion.grounded)),
    );
    out.insert(
        "distance".into(),
        Tag::Double(state.motion.distance.to_bits()),
    );
    // Keep Huracán's wire format byte-for-byte compatible with older saves.
    if state.model != 0 {
        out.insert("model".into(), Tag::Byte(state.model as i8));
    }
    for (key, uuid) in [
        ("owner", state.owner),
        ("driver", state.driver),
        ("passenger", state.passenger),
    ] {
        if let Some(uuid) = uuid {
            out.insert(
                key.into(),
                Tag::IntArray(vec![
                    (uuid >> 96) as i32,
                    (uuid >> 64) as i32,
                    (uuid >> 32) as i32,
                    uuid as i32,
                ]),
            );
        }
    }
    Ok(out)
}

pub(crate) fn decode(data: &Compound) -> Result<CarState, AttachmentError> {
    let double = |key: &str| match data.get(&key.into()) {
        Some(Tag::Double(bits)) => {
            let v = f64::from_bits(*bits);
            v.is_finite().then_some(v).ok_or(AttachmentError::Decode)
        }
        _ => Err(AttachmentError::Decode),
    };
    let float = |key: &str| match data.get(&key.into()) {
        Some(Tag::Float(bits)) => {
            let v = f32::from_bits(*bits);
            v.is_finite().then_some(v).ok_or(AttachmentError::Decode)
        }
        _ => Err(AttachmentError::Decode),
    };
    let uuid = |key: &str| match data.get(&key.into()) {
        Some(Tag::IntArray(words)) if words.len() == 4 => {
            Ok(Some(words.iter().fold(0u128, |uuid, &word| {
                (uuid << 32) | (word as u32) as u128
            })))
        }
        None => Ok(None),
        _ => Err(AttachmentError::Decode),
    };
    let model = match data.get(&"model".into()) {
        None => 0,
        Some(Tag::Byte(value)) if (0..=24).contains(value) => *value as u8,
        _ => return Err(AttachmentError::Decode),
    };
    let owner = uuid("owner")?;
    let driver = uuid("driver")?;
    let passenger = uuid("passenger")?;
    if driver.is_some() && driver == passenger {
        return Err(AttachmentError::Decode);
    }
    let optional_float = |key: &str, fallback: f32| match data.get(&key.into()) {
        None => Ok(fallback),
        Some(Tag::Float(bits)) => {
            let value = f32::from_bits(*bits);
            value
                .is_finite()
                .then_some(value)
                .ok_or(AttachmentError::Decode)
        }
        _ => Err(AttachmentError::Decode),
    };
    let grounded = match data.get(&"grounded".into()) {
        Some(Tag::Byte(value)) if (0..=1).contains(value) => *value != 0,
        _ => return Err(AttachmentError::Decode),
    };
    let steering = float("steering")?;
    let pedal = optional_float("pedal", 0.0)?;
    let state = CarState {
        owner,
        driver,
        passenger,
        model,
        motion: Motion {
            speed: double("speed")?,
            vertical: double("vertical")?,
            yaw: float("yaw")?,
            steering,
            grounded,
            distance: double("distance")?,
        },
        previous_steering: optional_float("previous_steering", steering)?,
        pedal,
        previous_pedal: optional_float("previous_pedal", pedal)?,
    };
    if state.motion.speed.abs() > 2.0
        || state.motion.vertical.abs() > 2.0
        || state.motion.yaw.abs() > 180.0
        || state.motion.steering.abs() > 1.01
        || state.previous_steering.abs() > 1.01
        || state.pedal.abs() > 1.01
        || state.previous_pedal.abs() > 1.01
        || !(0.0..1_000_000.0).contains(&state.motion.distance)
    {
        return Err(AttachmentError::Decode);
    }
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_with_owner() {
        let state = CarState {
            owner: Some(0x12345678_9abc_def0_0123_4567_89ab_cdef),
            driver: Some(42),
            passenger: Some(73),
            model: 0,
            previous_steering: 0.25,
            pedal: -0.5,
            previous_pedal: -0.25,
            motion: Motion {
                speed: 0.5,
                vertical: -0.08,
                yaw: -179.0,
                steering: 0.75,
                grounded: true,
                distance: 42.0,
            },
        };
        assert_eq!(decode(&encode(&state).unwrap()).unwrap(), state);
    }

    #[test]
    fn roles_keep_the_driver_and_promote_the_remaining_passenger() {
        let mut state = CarState::default();
        state.reconcile(&[42, 73]);
        assert_eq!((state.driver, state.passenger), (Some(42), Some(73)));
        state.reconcile(&[73, 42]);
        assert_eq!((state.driver, state.passenger), (Some(42), Some(73)));
        state.reconcile(&[42]);
        assert_eq!((state.driver, state.passenger), (Some(42), None));
        state.reconcile(&[42, 99]);
        state.reconcile(&[99]);
        assert_eq!((state.driver, state.passenger), (Some(99), None));
        state.reconcile(&[]);
        assert_eq!((state.driver, state.passenger), (None, None));
    }

    #[test]
    fn legacy_state_and_duplicate_riders_are_handled() {
        let mut data = encode(&CarState::default()).unwrap();
        data.remove(&"driver".into());
        data.remove(&"passenger".into());
        assert_eq!(decode(&data).unwrap(), CarState::default());
        data.insert("driver".into(), Tag::IntArray(vec![0, 0, 0, 7]));
        data.insert("passenger".into(), Tag::IntArray(vec![0, 0, 0, 7]));
        assert_eq!(decode(&data), Err(AttachmentError::Decode));
    }

    #[test]
    fn model_selection_is_persistent_and_legacy_defaults_to_huracan() {
        let selected = CarState {
            model: 13,
            ..Default::default()
        };
        let encoded = encode(&selected).unwrap();
        assert_eq!(encoded.get(&"model".into()), Some(&Tag::Byte(13)));
        assert_eq!(decode(&encoded).unwrap(), selected);

        let legacy = encode(&CarState::default()).unwrap();
        assert!(legacy.get(&"model".into()).is_none());
        assert_eq!(decode(&legacy).unwrap().model, 0);

        let mut invalid = legacy;
        invalid.insert("model".into(), Tag::Byte(25));
        assert_eq!(decode(&invalid), Err(AttachmentError::Decode));
    }

    #[test]
    fn missing_owner_and_invalid_values_are_handled() {
        assert_eq!(
            decode(&encode(&CarState::default()).unwrap()).unwrap(),
            CarState::default()
        );
        let mut invalid = encode(&CarState::default()).unwrap();
        invalid.insert("speed".into(), Tag::Double(f64::NAN.to_bits()));
        assert_eq!(decode(&invalid), Err(AttachmentError::Decode));
    }
}
