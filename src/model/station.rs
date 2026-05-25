use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use time::UtcDateTime;

use crate::model::Numeric;
use crate::model::enums::{
    Allegiance, CommodityCategory, Economy, FactionState, Government, StationService, StationState,
    StationType,
};

/// Economy proportion map for a station.
pub type EconomyMix = BTreeMap<Economy, Numeric>;

/// A station landing pad distribution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LandingPads {
    /// Number of large landing pads.
    pub large: u32,
    /// Number of medium landing pads.
    pub medium: u32,
    /// Number of small landing pads.
    pub small: u32,
}

/// A market commodity entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketCommodity {
    /// Commodity display name.
    pub name: String,
    /// Frontier symbol.
    pub symbol: String,
    /// Commodity category.
    pub category: CommodityCategory,
    /// Frontier commodity identifier.
    pub commodity_id: i32,
    /// Demand amount.
    pub demand: u32,
    /// Supply amount.
    pub supply: u32,
    /// Buy price in credits.
    pub buy_price: u32,
    /// Sell price in credits.
    pub sell_price: u32,
}

/// Market data for a station.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationMarket {
    /// Commodities available in market.
    pub commodities: Vec<MarketCommodity>,
    /// Illegal commodities at this station.
    pub prohibited_commodities: Vec<String>,
    /// Last market update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
}

/// Shipyard entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipyardShip {
    /// Ship name.
    pub name: String,
    /// Frontier symbol.
    pub symbol: String,
    /// Frontier ship identifier.
    pub ship_id: Numeric,
}

/// Shipyard data for a station.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationShipyard {
    /// Ships sold at this station.
    pub ships: Vec<ShipyardShip>,
    /// Last shipyard update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
}

/// Outfitting module entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutfittingModule {
    /// Module name.
    pub name: String,
    /// Frontier symbol.
    pub symbol: String,
    /// Frontier module identifier.
    pub module_id: Numeric,
    /// Module class.
    pub class: i32,
    /// Module rating.
    pub rating: String,
    /// Module category.
    pub category: String,
    /// Optional ship restriction for the module.
    pub ship: Option<String>,
}

/// Outfitting data for a station.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationOutfitting {
    /// Modules sold at this station.
    pub modules: Vec<OutfittingModule>,
    /// Last outfitting update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
}

/// A station from the Spansh dump.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    /// Station display name.
    pub name: String,
    /// Market identifier.
    #[serde(rename = "id")]
    pub market_id: u64,
    /// Last station update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
    /// Real name (used by colonisation stations).
    pub real_name: Option<String>,
    /// Carrier-specific displayed name.
    pub carrier_name: Option<String>,
    /// Controlling faction name.
    ///
    /// This field is guaranteed to be non-empty for stations created via serde
    /// because invalid entries are discarded in `deserialize_opt_station_vec`.
    pub controlling_faction: String,
    /// Controlling faction state.
    pub controlling_faction_state: FactionState,
    /// Distance from arrival point in kilometers.
    pub distance_to_arrival: Option<Numeric>,
    /// Primary economy.
    pub primary_economy: Option<Economy>,
    /// Secondary economy.
    pub secondary_economy: Option<Economy>,
    /// Economy composition map.
    pub economies: Option<EconomyMix>,
    /// Station allegiance.
    pub allegiance: Option<Allegiance>,
    /// Station government.
    pub government: Option<Government>,
    /// Services provided.
    pub services: Vec<StationService>,
    /// Station type.
    pub r#type: StationType,
    /// Station state.
    pub state: Option<StationState>,
    /// Latitude for planetary stations.
    pub latitude: Option<Numeric>,
    /// Longitude for planetary stations.
    pub longitude: Option<Numeric>,
    /// Landing pad breakdown.
    pub landing_pads: Option<LandingPads>,
    /// Carrier docking access mode.
    pub carrier_docking_access: Option<String>,
    /// Optional market data.
    pub market: Option<StationMarket>,
    /// Optional shipyard data.
    pub shipyard: Option<StationShipyard>,
    /// Optional outfitting data.
    pub outfitting: Option<StationOutfitting>,
}

/// Wire-format station used only at deserialization time.
///
/// This mirrors the dump schema where `controllingFaction` can be null/missing,
/// then `Station::from_raw` performs validation and drops invalid rows.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStation {
    /// Station display name.
    pub name: String,
    /// Market identifier.
    #[serde(rename = "id")]
    pub market_id: u64,
    /// Last station update timestamp.
    #[serde(deserialize_with = "crate::model::deserialize_utc_date_time")]
    pub update_time: UtcDateTime,
    /// Real name (used by colonisation stations).
    pub real_name: Option<String>,
    /// Carrier-specific displayed name.
    pub carrier_name: Option<String>,
    /// Controlling faction name.
    pub controlling_faction: Option<String>,
    /// Controlling faction state.
    pub controlling_faction_state: Option<FactionState>,
    /// Distance from arrival point in kilometers.
    pub distance_to_arrival: Option<Numeric>,
    /// Primary economy.
    pub primary_economy: Option<Economy>,
    /// Secondary economy.
    pub secondary_economy: Option<Economy>,
    /// Economy composition map.
    pub economies: Option<EconomyMix>,
    /// Station allegiance.
    pub allegiance: Option<Allegiance>,
    /// Station government.
    pub government: Option<Government>,
    /// Services provided.
    pub services: Option<Vec<StationService>>,
    /// Station type.
    pub r#type: Option<StationType>,
    /// Station state.
    pub state: Option<StationState>,
    /// Latitude for planetary stations.
    pub latitude: Option<Numeric>,
    /// Longitude for planetary stations.
    pub longitude: Option<Numeric>,
    /// Landing pad breakdown.
    pub landing_pads: Option<LandingPads>,
    /// Carrier docking access mode.
    pub carrier_docking_access: Option<String>,
    /// Optional market data.
    pub market: Option<StationMarket>,
    /// Optional shipyard data.
    pub shipyard: Option<StationShipyard>,
    /// Optional outfitting data.
    pub outfitting: Option<StationOutfitting>,
}

impl Station {
    /// Returns whether this station satisfies ingestion filter rules.
    pub fn should_be_kept(&self) -> bool {
        !Self::is_rejected_station_type(&self.r#type)
            && !self.name.trim().is_empty()
            && !self.controlling_faction.trim().is_empty()
    }

    /// Backward-compatible alias for `should_be_kept`.
    pub fn is_valid(&self) -> bool {
        self.should_be_kept()
    }

    /// Attempts to build a validated station from a wire-format station.
    ///
    /// Returns `None` when the station does not satisfy ingestion filter rules.
    fn from_raw(raw: RawStation) -> Option<Self> {
        let controlling_faction = raw.controlling_faction?.trim().to_string();
        if controlling_faction.is_empty()
            || raw.name.trim().is_empty()
            || raw.r#type.is_none()
            || raw.r#type.as_ref().is_some_and(Self::is_rejected_station_type)
        {
            return None;
        }

        Some(Self {
            name: raw.name,
            market_id: raw.market_id,
            update_time: raw.update_time,
            real_name: raw.real_name,
            carrier_name: raw.carrier_name,
            controlling_faction,
            controlling_faction_state: raw.controlling_faction_state.unwrap_or(FactionState::None),
            distance_to_arrival: raw.distance_to_arrival,
            primary_economy: raw.primary_economy,
            secondary_economy: raw.secondary_economy,
            economies: raw.economies,
            allegiance: raw.allegiance,
            government: raw.government,
            services: raw.services.unwrap_or_default(),
            r#type: raw.r#type.unwrap(), // Safe: we checked that r#type is not None above.
            state: raw.state,
            latitude: raw.latitude,
            longitude: raw.longitude,
            landing_pads: raw.landing_pads,
            carrier_docking_access: raw.carrier_docking_access,
            market: raw.market,
            shipyard: raw.shipyard,
            outfitting: raw.outfitting,
        })
    }

    /// Returns whether a station type is explicitly excluded by ingestion rules.
    fn is_rejected_station_type(station_type: &StationType) -> bool {
        matches!(
            station_type,
            StationType::DrakeClassCarrier
                | StationType::MegaShip
                | StationType::Settlement
                | StationType::SurfaceSettlement
        )
    }
}

impl<'de> Deserialize<'de> for Station {
    /// Deserializes one station and enforces the station keep rules.
    ///
    /// This single-item path is strict: invalid stations produce an error.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawStation::deserialize(deserializer)?;
        Self::from_raw(raw)
            .ok_or_else(|| serde::de::Error::custom("station did not satisfy ingestion keep rules"))
    }
}

/// Deserializes an optional station vector and silently drops invalid stations.
///
/// This is the lenient ingestion path used by system/body station lists.
pub(crate) fn deserialize_opt_station_vec<'de, D>(
    deserializer: D,
) -> Result<Vec<Station>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<Vec<RawStation>>::deserialize(deserializer)?;
    match raw {
        None => Ok(Vec::new()),
        Some(stations) => Ok(stations
            .into_iter()
            .filter_map(Station::from_raw)
            .collect::<Vec<_>>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::format_description;

    /// Creates a minimal valid `RawStation` for testing purposes.
    ///
    /// This helper provides a base station with valid required fields.
    /// Individual test cases can override specific fields as needed.
    fn create_test_raw_station() -> RawStation {
        let fmt = format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
        let pdt = time::PrimitiveDateTime::parse("2026-01-01 12:00:00", fmt)
            .expect("test datetime should be valid");

        RawStation {
            name: "Test Station".to_string(),
            market_id: 12345u64,
            update_time: time::UtcDateTime::new(pdt.date(), pdt.time()),
            real_name: None,
            carrier_name: None,
            controlling_faction: Some("Test Faction".to_string()),
            controlling_faction_state: None,
            distance_to_arrival: None,
            primary_economy: None,
            secondary_economy: None,
            economies: None,
            allegiance: None,
            government: None,
            services: None,
            r#type: Some(StationType::OrbisStarport),
            state: None,
            latitude: None,
            longitude: None,
            landing_pads: None,
            carrier_docking_access: None,
            market: None,
            shipyard: None,
            outfitting: None,
        }
    }

    /// Tests that `from_raw` returns `Some(Station)` when all validations pass.
    ///
    /// This test verifies the happy path where a valid raw station is converted
    /// to a validated station with correct field mapping.
    #[test]
    fn from_raw_returns_some_when_all_validations_pass() {
        let raw = create_test_raw_station();

        let result = Station::from_raw(raw.clone());

        assert!(result.is_some(), "from_raw should return Some when all fields are valid");
        let station = result.unwrap();
        assert_eq!(station.name, "Test Station");
        assert_eq!(station.market_id, 12345u64);
        assert_eq!(station.controlling_faction, "Test Faction");
        assert_eq!(station.r#type, StationType::OrbisStarport);
        assert_eq!(
            station.controlling_faction_state,
            FactionState::None,
            "controlling_faction_state should default to None when not provided"
        );
    }

    /// Tests that `from_raw` returns `None` when `controlling_faction` is `None`.
    ///
    /// This test verifies that stations without a controlling faction are rejected
    /// during the validation phase.
    #[test]
    fn from_raw_returns_none_when_controlling_faction_is_none() {
        let mut raw = create_test_raw_station();
        raw.controlling_faction = None;

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when controlling_faction is None"
        );
    }

    /// Tests that `from_raw` returns `None` when `controlling_faction` is an empty string.
    ///
    /// Empty factions (after trimming) must be rejected to ensure data integrity.
    #[test]
    fn from_raw_returns_none_when_controlling_faction_is_empty_after_trim() {
        let mut raw = create_test_raw_station();
        raw.controlling_faction = Some("   ".to_string());

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when controlling_faction is empty after trimming"
        );
    }

    /// Tests that `from_raw` returns `None` when station name is empty after trimming.
    ///
    /// Stations must have a non-empty name for valid identification.
    #[test]
    fn from_raw_returns_none_when_name_is_empty_after_trim() {
        let mut raw = create_test_raw_station();
        raw.name = "   ".to_string();

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when name is empty after trimming"
        );
    }

    /// Tests that `from_raw` returns `None` when station type is `Drake-Class Carrier`.
    ///
    /// Drake-Class Carriers are explicitly excluded from ingestion.
    #[test]
    fn from_raw_returns_none_when_type_is_drake_class_carrier() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::DrakeClassCarrier);

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when type is DrakeClassCarrier"
        );
    }

    /// Tests that `from_raw` returns `None` when station type is `Mega Ship`.
    ///
    /// Mega Ships are explicitly excluded from ingestion.
    #[test]
    fn from_raw_returns_none_when_type_is_mega_ship() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::MegaShip);

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when type is MegaShip"
        );
    }

    /// Tests that `from_raw` returns `None` when station type is `Settlement`.
    ///
    /// Settlements are explicitly excluded from ingestion.
    #[test]
    fn from_raw_returns_none_when_type_is_settlement() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::Settlement);

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when type is Settlement"
        );
    }

    /// Tests that `from_raw` returns `None` when station type is `Surface Settlement`.
    ///
    /// Surface Settlements are explicitly excluded from ingestion.
    #[test]
    fn from_raw_returns_none_when_type_is_surface_settlement() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::SurfaceSettlement);

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when type is SurfaceSettlement"
        );
    }

    /// Tests that `from_raw` returns `None` when station type is `None`.
    ///
    /// Stations must have a type specified to be valid. A missing type indicates
    /// incomplete data and the station should be rejected.
    #[test]
    fn from_raw_returns_none_when_type_is_none() {
        let mut raw = create_test_raw_station();
        raw.r#type = None;

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when type is None"
        );
    }

    /// Tests that `from_raw` correctly trims whitespace from faction name.
    ///
    /// Whitespace in faction names should be trimmed during validation, and the
    /// trimmed value should be stored in the result.
    #[test]
    fn from_raw_trims_whitespace_from_controlling_faction() {
        let mut raw = create_test_raw_station();
        raw.controlling_faction = Some("  Valid Faction  ".to_string());

        let result = Station::from_raw(raw);

        assert!(result.is_some());
        assert_eq!(result.unwrap().controlling_faction, "Valid Faction");
    }

    /// Tests that `from_raw` accepts valid station types other than rejected ones.
    ///
    /// Verifies that Outpost stations (a valid type) pass validation.
    #[test]
    fn from_raw_accepts_outpost_station_type() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::Outpost);

        let result = Station::from_raw(raw);

        assert!(
            result.is_some(),
            "from_raw should accept Outpost station type"
        );
        assert_eq!(result.unwrap().r#type, StationType::Outpost);
    }

    /// Tests that `from_raw` accepts valid station types like Coriolis Starport.
    ///
    /// Verifies that Coriolis Starport (another valid type) passes validation.
    #[test]
    fn from_raw_accepts_coriolis_starport_station_type() {
        let mut raw = create_test_raw_station();
        raw.r#type = Some(StationType::CoriolisStarport);

        let result = Station::from_raw(raw);

        assert!(
            result.is_some(),
            "from_raw should accept CoriolisStarport station type"
        );
        assert_eq!(result.unwrap().r#type, StationType::CoriolisStarport);
    }

    /// Tests that `from_raw` defaults `controlling_faction_state` to `FactionState::None` when missing.
    ///
    /// Optional faction state should default to None when not provided in raw data.
    #[test]
    fn from_raw_defaults_controlling_faction_state_to_none() {
        let mut raw = create_test_raw_station();
        raw.controlling_faction_state = None;

        let result = Station::from_raw(raw);

        assert!(result.is_some());
        assert_eq!(
            result.unwrap().controlling_faction_state,
            FactionState::None
        );
    }

    /// Tests that `from_raw` preserves the provided `controlling_faction_state`.
    ///
    /// When faction state is explicitly provided, it should be preserved in the result.
    #[test]
    fn from_raw_preserves_controlling_faction_state_when_provided() {
        let mut raw = create_test_raw_station();
        raw.controlling_faction_state = Some(FactionState::Boom);

        let result = Station::from_raw(raw);

        assert!(result.is_some());
        assert_eq!(
            result.unwrap().controlling_faction_state,
            FactionState::Boom
        );
    }

    /// Tests that `from_raw` defaults services to empty vector when missing.
    ///
    /// Optional services should default to an empty vector when not provided.
    #[test]
    fn from_raw_defaults_services_to_empty_when_missing() {
        let mut raw = create_test_raw_station();
        raw.services = None;

        let result = Station::from_raw(raw);

        assert!(result.is_some());
        assert!(
            result.unwrap().services.is_empty(),
            "services should default to empty vector"
        );
    }

    /// Tests that `from_raw` preserves provided services.
    ///
    /// When services are provided, they should be preserved in the result.
    #[test]
    fn from_raw_preserves_services_when_provided() {
        let mut raw = create_test_raw_station();
        raw.services = Some(vec![StationService::Dock, StationService::Market]);

        let result = Station::from_raw(raw);

        assert!(result.is_some());
        let services = result.unwrap().services;
        assert_eq!(services.len(), 2);
        assert!(services.contains(&StationService::Dock));
        assert!(services.contains(&StationService::Market));
    }

    /// Tests that multiple validation failures are caught (e.g., empty name AND empty faction).
    ///
    /// When multiple validation conditions fail, the function should still return None.
    #[test]
    fn from_raw_returns_none_when_multiple_validations_fail() {
        let mut raw = create_test_raw_station();
        raw.name = "".to_string();
        raw.controlling_faction = Some("  ".to_string());

        let result = Station::from_raw(raw);

        assert!(
            result.is_none(),
            "from_raw should return None when both name and faction validation fail"
        );
    }
}

