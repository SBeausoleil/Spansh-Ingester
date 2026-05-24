use serde::{Deserialize, Serialize};

use crate::model::enums::{Allegiance, FactionState, Government};
use crate::model::Numeric;

/// A faction state entry with optional trend value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactionStateEntry {
    /// The faction state represented by this entry.
    pub state: Option<FactionState>,
    /// Optional trend of the state.
    pub trend: Option<Numeric>,
}

/// A full faction description within a system context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Faction {
    /// Name of the faction.
    pub name: String,
    /// Current state of the faction.
    pub state: Option<FactionState>,
    /// Allegiance of the faction.
    pub allegiance: Option<Allegiance>,
    /// Government of the faction.
    pub government: Option<Government>,
    /// Influence in the range [0, 1] when present.
    pub influence: Option<Numeric>,
    /// Currently active states.
    #[serde(default)]
    pub active_states: Vec<FactionStateEntry>,
    /// Pending states.
    #[serde(default)]
    pub pending_states: Vec<FactionStateEntry>,
    /// Recovering states.
    #[serde(default)]
    pub recovering_states: Vec<FactionStateEntry>,
}

impl Faction {
    /// Creates a minimal faction entry with only a name and no additional attributes.
    ///
    /// This is used to represent station controlling factions that do not have
    /// full faction data in the system's faction list.
    pub fn minimal(name: String) -> Self {
        Self {
            name,
            state: None,
            allegiance: None,
            government: None,
            influence: None,
            active_states: vec![],
            pending_states: vec![],
            recovering_states: vec![],
        }
    }
}
