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
            r#type: raw.r#type.unwrap(), // Safe because we checked for None above.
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
