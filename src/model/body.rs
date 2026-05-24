use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::UtcDateTime;

use crate::model::enums::{
    AtmosphereType, BodyParentType, BodySubType, BodyType, CodexGenus, Luminosity, ReserveLevel,
    RingType, SpectralClass, TerraformingState, VolcanismType,
};
use crate::model::Numeric;
use crate::model::station::Station;

/// Parent references for a body, encoded as one-key objects in the dump.
pub type BodyParent = BTreeMap<BodyParentType, u64>;

/// Arbitrary composition map (component -> percent/value).
pub type CompositionMap = BTreeMap<String, Numeric>;

/// Attribute timestamp map (attribute -> parsed UTC timestamp).
pub type TimestampMap = BTreeMap<String, UtcDateTime>;

/// Signal count map (signal key -> count).
pub type SignalMap = BTreeMap<String, u32>;

/// Signals attached to a body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BodySignals {
    /// Signal counts by signal key.
    pub signals: Option<SignalMap>,
    /// Last update timestamp for the signal data.
    #[serde(default, deserialize_with = "crate::model::deserialize_opt_utc_date_time")]
    pub update_time: Option<UtcDateTime>,
    /// Biological genuses present on the body.
    #[serde(default)]
    pub genuses: Vec<CodexGenus>,
}

/// Signals attached to a belt or ring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeltRingSignals {
    /// Signal counts by signal key.
    pub signals: SignalMap,
    /// Last update timestamp for this signal set.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
}

/// Shared shape of a ring or belt entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RingOrBelt {
    /// Name of the ring/belt.
    pub name: String,
    /// Ring type.
    pub r#type: RingType,
    /// Mass in megatonnes.
    pub mass: Numeric,
    /// Inner radius in kilometers.
    pub inner_radius: Numeric,
    /// Outer radius in kilometers.
    pub outer_radius: Numeric,
    /// Optional 64-bit ID.
    pub id64: Option<u64>,
    /// Optional signal information.
    pub signals: Option<BeltRingSignals>,
}

/// A body from the Spansh dump (planet, star, or barycentre).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    /// 64-bit body identifier.
    pub id64: u64,
    /// Body identifier within the system.
    pub body_id: u64,
    /// Body display name.
    pub name: String,
    /// Last update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
    /// Body type.
    pub r#type: Option<BodyType>,
    /// Body subtype.
    pub sub_type: Option<BodySubType>,
    /// Orbital period in days.
    pub orbital_period: Option<Numeric>,
    /// Semi-major axis in kilometers.
    pub semi_major_axis: Option<Numeric>,
    /// Orbital eccentricity.
    pub orbital_eccentricity: Option<Numeric>,
    /// Orbital inclination in degrees.
    pub orbital_inclination: Option<Numeric>,
    /// Argument of periapsis in degrees.
    pub arg_of_periapsis: Option<Numeric>,
    /// Mean anomaly in degrees.
    pub mean_anomaly: Option<Numeric>,
    /// Ascending node in degrees.
    pub ascending_node: Option<Numeric>,
    /// Per-field update timestamps.
    #[serde(default, deserialize_with = "crate::model::deserialize_opt_utc_date_time_map")]
    pub timestamps: Option<TimestampMap>,
    /// Planetary stations physically located on this body.
    #[serde(default, deserialize_with = "crate::model::station::deserialize_opt_station_vec")]
    pub stations: Vec<Station>,
    /// Distance from arrival point in kilometers.
    pub distance_to_arrival: Option<Numeric>,
    /// Whether this star is the main star in its system.
    pub main_star: Option<bool>,
    /// Age in years.
    #[serde(default, deserialize_with = "crate::model::deserialize_u64_or_zero")]
    pub age: u64,
    /// Spectral class value constrained by the database domain.
    pub spectral_class: Option<SpectralClass>,
    /// Luminosity class.
    pub luminosity: Option<Luminosity>,
    /// Absolute magnitude.
    pub absolute_magnitude: Option<Numeric>,
    /// Mass ratio relative to Sol.
    pub solar_masses: Option<Numeric>,
    /// Radius ratio relative to Sol.
    pub solar_radius: Option<Numeric>,
    /// Surface temperature in Kelvin.
    pub surface_temperature: Option<Numeric>,
    /// Rotation period in days.
    pub rotational_period: Option<Numeric>,
    /// Whether the body is tidally locked.
    pub rotational_period_tidally_locked: Option<bool>,
    /// Axial tilt in radians.
    pub axial_tilt: Option<Numeric>,
    /// Parent chain entries.
    #[serde(default)]
    pub parents: Vec<BodyParent>,
    /// Whether a planet is landable.
    pub is_landable: Option<bool>,
    /// Gravity relative to Earth.
    pub gravity: Option<Numeric>,
    /// Mass relative to Earth.
    pub earth_masses: Option<Numeric>,
    /// Radius in kilometers.
    pub radius: Option<Numeric>,
    /// Surface pressure in atmospheres.
    pub surface_pressure: Option<Numeric>,
    /// Volcanism type.
    pub volcanism_type: Option<VolcanismType>,
    /// Atmosphere type constrained by the database domain.
    pub atmosphere_type: Option<AtmosphereType>,
    /// Atmosphere composition map.
    pub atmosphere_composition: Option<CompositionMap>,
    /// Solid composition map.
    pub solid_composition: Option<CompositionMap>,
    /// Terraforming state.
    pub terraforming_state: Option<TerraformingState>,
    /// Material composition map.
    pub materials: Option<CompositionMap>,
    /// Planetary biological/geological signals.
    pub signals: Option<BodySignals>,
    /// Reserve level.
    pub reserve_level: Option<ReserveLevel>,
    /// Rings attached to this body.
    #[serde(default)]
    pub rings: Vec<RingOrBelt>,
    /// Belts attached to this body.
    #[serde(default)]
    pub belts: Vec<RingOrBelt>,
}


