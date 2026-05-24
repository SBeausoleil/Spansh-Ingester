use std::collections::BTreeMap;

use postgres_types::{ToSql, to_sql_checked};

use crate::model::enums::{
    Allegiance, AtmosphereType, BeltRingKind, BodyParentType, BodySubType, BodyType, CodexGenus,
    CommodityCategory, Economy, FactionState, FactionStateBucket, Government, Luminosity,
    PowerName, PowerState, ReserveLevel, RingType, Security, SpectralClass, StationService,
    StationState, StationType, TerraformingState, ThargoidState, VolcanismType,
};
use crate::model::Numeric;

/// Unsigned 64-bit identifier used by the `elite.u64` domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EliteId64(pub u64);

impl ToSql for EliteId64 {
    fn to_sql(&self, _ty: &postgres_types::Type, out: &mut postgres::types::private::BytesMut) -> Result<postgres_types::IsNull, Box<dyn std::error::Error + Sync + Send>>
    where
        Self: Sized {
        rust_decimal::Decimal::from(self.0).to_sql(&postgres_types::Type::NUMERIC, out)

    }

    fn accepts(ty: &postgres_types::Type) -> bool
    where
        Self: Sized {
        rust_decimal::Decimal::accepts(ty)
            || (ty.schema() == "elite" && ty.name() == "u64")
    }

    to_sql_checked!();
}


/// Timestamp value stored in `timestamp without time zone` columns.
pub type DbTimestamp = String;

/// JSON object with string values.
pub type JsonStringMap = BTreeMap<String, String>;

/// JSON object with exact decimal values.
pub type JsonNumericMap = BTreeMap<String, Numeric>;

/// JSON object with signal counts.
pub type JsonSignalCountMap = BTreeMap<String, u32>;

/// Row for `elite.system`.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemRow {
    pub id64: EliteId64,
    pub name: String,
    pub coord_x: f64,
    pub coord_y: f64,
    pub coord_z: f64,
    pub allegiance: Option<Allegiance>,
    pub government: Option<Government>,
    pub primary_economy: Option<Economy>,
    pub secondary_economy: Option<Economy>,
    pub security: Option<Security>,
    pub population: Option<u64>,
    pub body_count: Option<u32>,
    pub updated_at: DbTimestamp,
    pub controlling_power: Option<PowerName>,
    pub power_state: Option<PowerState>,
    pub power_state_control_progress: Option<Numeric>,
    pub power_state_reinforcement: Option<Numeric>,
    pub power_state_undermining: Option<Numeric>,
    pub timestamps: Option<JsonStringMap>,
}

/// Row for `elite.body`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyRow {
    pub system_id64: EliteId64,
    pub body_id: EliteId64,
    pub id64: EliteId64,
    pub name: String,
    pub update_time: DbTimestamp,
    pub r#type: Option<BodyType>,
    pub sub_type: Option<BodySubType>,
    pub orbital_period: Option<Numeric>,
    pub semi_major_axis: Option<Numeric>,
    pub orbital_eccentricity: Option<Numeric>,
    pub orbital_inclination: Option<Numeric>,
    pub arg_of_periapsis: Option<Numeric>,
    pub mean_anomaly: Option<Numeric>,
    pub ascending_node: Option<Numeric>,
    pub distance_to_arrival: Option<Numeric>,
    pub main_star: Option<bool>,
    pub age: Option<u32>,
    pub spectral_class: Option<SpectralClass>,
    pub luminosity: Option<Luminosity>,
    pub absolute_magnitude: Option<Numeric>,
    pub solar_masses: Option<Numeric>,
    pub solar_radius: Option<Numeric>,
    pub surface_temperature: Option<Numeric>,
    pub rotational_period: Option<Numeric>,
    pub rotational_period_tidally_locked: Option<bool>,
    pub axial_tilt: Option<Numeric>,
    pub is_landable: Option<bool>,
    pub gravity: Option<Numeric>,
    pub earth_masses: Option<Numeric>,
    pub radius: Option<Numeric>,
    pub surface_pressure: Option<Numeric>,
    pub volcanism_type: Option<VolcanismType>,
    pub atmosphere_type: Option<AtmosphereType>,
    pub atmosphere_composition: Option<JsonNumericMap>,
    pub solid_composition: Option<JsonNumericMap>,
    pub terraforming_state: Option<TerraformingState>,
    pub materials: Option<JsonNumericMap>,
    pub reserve_level: Option<ReserveLevel>,
}

/// Row for `elite.body_timestamp`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyTimestampRow {
    pub system_id64: EliteId64,
    pub body_id: EliteId64,
    pub field_name: String,
    pub updated_at: DbTimestamp,
}

/// Row for `elite.body_parent`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyParentRow {
    pub system_id64: EliteId64,
    pub body_id: EliteId64,
    pub parent_order: i16,
    pub parent_type: BodyParentType,
    pub parent_body_id: EliteId64,
}

/// Row for `elite.body_signal`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodySignalRow {
    pub system_id64: EliteId64,
    pub body_id: EliteId64,
    pub signal_counts: Option<JsonSignalCountMap>,
    pub update_time: Option<DbTimestamp>,
    pub genuses: Option<Vec<CodexGenus>>,
}

/// Row for `elite.body_belt_ring`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyBeltRingRow {
    pub id: i64,
    pub system_id64: EliteId64,
    pub body_id: EliteId64,
    pub kind: BeltRingKind,
    pub name: String,
    pub r#type: RingType,
    pub mass: Numeric,
    pub inner_radius: Numeric,
    pub outer_radius: Numeric,
    pub id64: Option<EliteId64>,
}

/// Row for `elite.body_belt_ring_signal`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyBeltRingSignalRow {
    pub belt_ring_id: i64,
    pub signal_counts: JsonSignalCountMap,
    pub update_time: DbTimestamp,
}

/// Row for `elite.station`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationRow {
    pub id: i64,
    pub system_id64: EliteId64,
    pub body_id: Option<EliteId64>,
    pub name: String,
    pub market_id: i64,
    pub update_time: DbTimestamp,
    pub real_name: Option<String>,
    pub carrier_name: Option<String>,
    pub controlling_faction: Option<String>,
    pub controlling_faction_state: Option<FactionState>,
    pub distance_to_arrival: Option<Numeric>,
    pub primary_economy: Option<Economy>,
    pub secondary_economy: Option<Economy>,
    pub economies: Option<JsonNumericMap>,
    pub allegiance: Option<Allegiance>,
    pub government: Option<Government>,
    pub services: Option<Vec<StationService>>,
    pub r#type: Option<StationType>,
    pub state: Option<StationState>,
    pub latitude: Option<Numeric>,
    pub longitude: Option<Numeric>,
    pub landing_pad_large: Option<u32>,
    pub landing_pad_medium: Option<u32>,
    pub landing_pad_small: Option<u32>,
    pub carrier_docking_access: Option<String>,
}

/// Row for `elite.station_market`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationMarketRow {
    pub station_id: i64,
    pub prohibited_commodities: Vec<String>,
    pub update_time: DbTimestamp,
}

/// Row for `elite.station_market_commodity`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationMarketCommodityRow {
    pub id: i64,
    pub station_id: i64,
    pub name: String,
    pub symbol: String,
    pub category: CommodityCategory,
    pub commodity_id: i32,
    pub demand: u32,
    pub supply: u32,
    pub buy_price: u32,
    pub sell_price: u32,
}

/// Row for `elite.station_shipyard`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationShipyardRow {
    pub station_id: i64,
    pub update_time: DbTimestamp,
}

/// Row for `elite.station_shipyard_ship`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationShipyardShipRow {
    pub id: i64,
    pub station_id: i64,
    pub name: String,
    pub symbol: String,
    pub ship_id: Numeric,
}

/// Row for `elite.station_outfitting`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationOutfittingRow {
    pub station_id: i64,
    pub update_time: DbTimestamp,
}

/// Row for `elite.station_outfitting_module`.
#[derive(Debug, Clone, PartialEq)]
pub struct StationOutfittingModuleRow {
    pub id: i64,
    pub station_id: i64,
    pub name: String,
    pub symbol: String,
    pub module_id: Numeric,
    pub class: i32,
    pub rating: String,
    pub category: String,
    pub ship: Option<String>,
}

/// Row for `elite.faction`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionRow {
    pub system_id64: EliteId64,
    pub name: String,
    pub state: Option<FactionState>,
    pub allegiance: Option<Allegiance>,
    pub government: Option<Government>,
    pub influence: Option<Numeric>,
}

/// Row for `elite.faction_state`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionStateRow {
    pub system_id64: EliteId64,
    pub faction_name: String,
    pub bucket: FactionStateBucket,
    pub state: FactionState,
    pub trend: Option<Numeric>,
}

/// Row for `elite.system_controlling_faction`.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemControllingFactionRow {
    pub system_id64: EliteId64,
    pub faction_name: String,
    pub state: Option<FactionState>,
    pub allegiance: Option<Allegiance>,
    pub government: Option<Government>,
    pub influence: Option<Numeric>,
}

/// Row for `elite.system_controlling_faction_state`.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemControllingFactionStateRow {
    pub system_id64: EliteId64,
    pub bucket: FactionStateBucket,
    pub state: FactionState,
    pub trend: Option<Numeric>,
}

/// Row for `elite.system_power`.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemPowerRow {
    pub id: i64,
    pub system_id64: EliteId64,
    pub power: Option<PowerName>,
}

/// Row for `elite.power_conflict_progress`.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerConflictProgressRow {
    pub id: i64,
    pub system_id64: EliteId64,
    pub power: Option<PowerName>,
    pub progress: Numeric,
}

/// Row for `elite.thargoid_war`.
#[derive(Debug, Clone, PartialEq)]
pub struct ThargoidWarRow {
    pub system_id64: EliteId64,
    pub current_state: Option<ThargoidState>,
    pub success_state: Option<ThargoidState>,
    pub failure_state: Option<ThargoidState>,
    pub progress: Option<Numeric>,
    pub days_remaining: Option<Numeric>,
    pub ports_remaining: Option<Numeric>,
    pub success_reached: Option<bool>,
}

