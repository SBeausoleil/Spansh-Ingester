use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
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
///
/// ## Automatic Faction Normalization
///
/// When deserialized from JSON, this struct automatically ensures that all referenced
/// factions are present in the `factions` vector. This includes:
/// - The controlling faction (if set)
/// - All controlling factions from system-level stations
/// - All controlling factions from body-level stations
///
/// Factions that are not explicitly in the JSON's `factions` array are added as
/// minimal entries (with only a name, no additional attributes). This guarantees
/// that database foreign key constraints will be satisfied.
///
/// For manually constructed instances, call `ensure_all_factions_present()` once construction
/// is completed to maintain this invariant.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
    #[serde(default)]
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

impl StarSystem {
    /// Ensures all factions referenced by this system are present in the factions vector.
    ///
    /// This method adds minimal faction entries for:
    /// - The controlling faction (if not already present)
    /// - All station controlling factions (system-level and body-level)
    ///
    /// This guarantees that foreign key relationships in the database will be satisfied
    /// and prevents insertion errors.
    ///
    /// ## When to Call This Method
    ///
    /// - **Automatic**: When deserializing from JSON, this is called automatically.
    /// - **Manual**: Call this after manually constructing or modifying a `StarSystem`,
    ///   especially after:
    ///   - Setting or changing the `controlling_faction`
    ///   - Adding or modifying stations in `stations` or `bodies[].stations`
    ///   - Adding or modifying `bodies` that contain stations
    ///
    /// It is safe to call this method multiple times; it will not create duplicate factions.
    ///
    /// ## Example
    ///
    /// ```ignore
    /// let mut system = StarSystem { /* ... */ };
    /// system.controlling_faction = Some(faction);
    /// system.bodies.push(body_with_stations);
    ///
    /// // Ensure all referenced factions are present
    /// system.ensure_all_factions_present();
    /// ```
    pub fn ensure_all_factions_present(&mut self) {
        use std::collections::HashSet;

        // Collect existing faction names
        let mut existing_names: HashSet<String> = self
            .factions
            .iter()
            .map(|f| f.name.clone())
            .collect();

        // Ensure controlling faction is present
        if let Some(ref controlling) = self.controlling_faction {
            if !existing_names.contains(&controlling.name) {
                self.factions.push(controlling.clone());
                existing_names.insert(controlling.name.clone());
            }
        }

        // Collect all station controlling faction names
        let mut station_faction_names = HashSet::new();

        // System-level stations
        for station in &self.stations {
            station_faction_names.insert(station.controlling_faction.clone());
        }

        // Body-level stations
        for body in &self.bodies {
            for station in &body.stations {
                station_faction_names.insert(station.controlling_faction.clone());
            }
        }

        // Add minimal faction entries for any station controlling factions not already present
        for faction_name in station_faction_names {
            if !existing_names.contains(&faction_name) {
                self.factions.push(Faction::minimal(faction_name.clone()));
                existing_names.insert(faction_name);
            }
        }
    }
}

/// Wire-format system used only at deserialization time.
///
/// This mirrors the `StarSystem` schema but is used internally to deserialize
/// and then normalize factions via `ensure_all_factions_present`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStarSystem {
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
    #[serde(default)]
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

impl<'de> Deserialize<'de> for StarSystem {
    /// Deserializes a StarSystem and automatically ensures all factions are present.
    ///
    /// This custom deserializer guarantees that the faction normalization invariant
    /// is always maintained when loading systems from JSON.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawStarSystem::deserialize(deserializer)?;

        let mut system = StarSystem {
            id64: raw.id64,
            name: raw.name,
            coords: raw.coords,
            allegiance: raw.allegiance,
            government: raw.government,
            primary_economy: raw.primary_economy,
            secondary_economy: raw.secondary_economy,
            security: raw.security,
            population: raw.population,
            body_count: raw.body_count,
            date: raw.date,
            bodies: raw.bodies,
            stations: raw.stations,
            controlling_faction: raw.controlling_faction,
            factions: raw.factions,
            power_state: raw.power_state,
            power_conflict_progress: raw.power_conflict_progress,
            powers: raw.powers,
            timestamps: raw.timestamps,
            controlling_power: raw.controlling_power,
            power_state_control_progress: raw.power_state_control_progress,
            power_state_reinforcement: raw.power_state_reinforcement,
            power_state_undermining: raw.power_state_undermining,
            thargoid_war: raw.thargoid_war,
        };

        // Automatically normalize factions after deserialization
        system.ensure_all_factions_present();

        Ok(system)
    }
}
