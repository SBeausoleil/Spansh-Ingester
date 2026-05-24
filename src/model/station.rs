use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::UtcDateTime;

use crate::model::enums::{
    Allegiance, CommodityCategory, Economy, FactionState, Government, StationService, StationState,
    StationType,
};
use crate::model::Numeric;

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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

