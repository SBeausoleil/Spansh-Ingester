use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::UtcDateTime;

use crate::model::body::Body;
use crate::model::enums::{
    Allegiance, Economy, Government, PowerName, PowerState, Security, ThargoidState,
};
use crate::model::faction::Faction;
use crate::model::station::Station;
use crate::model::Numeric;

/// The top-level JSON shape of a Spansh galaxy dump.
pub type GalaxyDump = Vec<StarSystem>;

/// Coordinates of a system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    /// X coordinate.
    pub x: f64,
    /// Y coordinate.
    pub y: f64,
    /// Z coordinate.
    pub z: f64,
}

/// Update timestamp map (field name -> timestamp string).
pub type TimestampMap = BTreeMap<String, String>;

/// Progress entry for a power conflict.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerConflictProgressEntry {
    /// Power that this progress entry belongs to.
    pub power: Option<PowerName>,
    /// Progress value.
    pub progress: Numeric,
}

/// Thargoid war projection for a system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThargoidWar {
    /// Current state.
    pub current_state: Option<ThargoidState>,
    /// State reached when the players win.
    pub success_state: Option<ThargoidState>,
    /// State reached when the players lose.
    pub failure_state: Option<ThargoidState>,
    /// Current conflict progress [0, 1] when present.
    pub progress: Option<Numeric>,
    /// Days remaining when present.
    #[serde(default, deserialize_with = "crate::model::deserialize_numeric_or_zero")]
    pub days_remaining: Numeric,
    /// Ports remaining when present.
    #[serde(default, deserialize_with = "crate::model::deserialize_numeric_or_zero")]
    pub ports_remaining: Numeric,
    /// Whether success state was reached.
    pub success_reached: Option<bool>,
}

/// A full system entry from the Spansh dump.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StarSystem {
    /// 64-bit system identifier.
    pub id64: u64,
    /// System name.
    pub name: String,
    /// 3D coordinates.
    pub coords: Coordinates,
    /// System allegiance.
    pub allegiance: Option<Allegiance>,
    /// System government.
    pub government: Option<Government>,
    /// Primary economy.
    pub primary_economy: Option<Economy>,
    /// Secondary economy.
    pub secondary_economy: Option<Economy>,
    /// Security level.
    pub security: Option<Security>,
    /// Population.
    #[serde(default, deserialize_with = "crate::model::deserialize_u64_or_zero")]
    pub population: u64,
    /// Number of bodies in the system.
    #[serde(default, deserialize_with = "crate::model::deserialize_u32_or_zero")]
    pub body_count: u32,
    /// Last update timestamp for this system.
    #[serde(rename = "date", deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub date: UtcDateTime,
    /// All bodies in the system.
    pub bodies: Vec<Body>,
    /// Space stations in the system.
    #[serde(default, deserialize_with = "crate::model::station::deserialize_opt_station_vec")]
    pub stations: Vec<Station>,
    /// Controlling faction.
    pub controlling_faction: Option<Faction>,
    /// All factions with influence in the system.
    pub factions: Vec<Faction>,
    /// Current power state.
    pub power_state: Option<PowerState>,
    /// Progress details for powers.
    #[serde(default)]
    pub power_conflict_progress: Vec<PowerConflictProgressEntry>,
    /// Powers that influence this system.
    #[serde(default)]
    pub powers: Vec<Option<PowerName>>,
    /// Per-field timestamp map.
    pub timestamps: Option<TimestampMap>,
    /// Controlling power.
    pub controlling_power: Option<PowerName>,
    /// Control progress value.
    pub power_state_control_progress: Option<Numeric>,
    /// Reinforcement progress value.
    pub power_state_reinforcement: Option<Numeric>,
    /// Undermining progress value.
    pub power_state_undermining: Option<Numeric>,
    /// Thargoid war information.
    pub thargoid_war: Option<ThargoidWar>,
}

