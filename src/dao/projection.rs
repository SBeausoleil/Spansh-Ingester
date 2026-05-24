use core::fmt;
use std::collections::{BTreeMap, HashSet};

use exn::{Result, bail};

use crate::dao::db::EliteId64;
use crate::model::body::{Body, BodySignals, RingOrBelt};
use crate::dao::db::{
    BodyBeltRingRow, BodyBeltRingSignalRow, BodyParentRow, BodyRow, BodySignalRow, BodyTimestampRow,
    FactionRow, FactionStateRow, PowerConflictProgressRow, StationMarketCommodityRow,
    StationMarketRow, StationOutfittingModuleRow, StationOutfittingRow, StationRow,
    StationShipyardRow, StationShipyardShipRow, SystemControllingFactionRow,
    SystemControllingFactionStateRow, SystemPowerRow, SystemRow, ThargoidWarRow,
};
use crate::model::enums::{BeltRingKind, Economy, FactionStateBucket, PowerName};
use crate::model::faction::Faction;
use crate::model::station::Station;
use crate::model::system::{GalaxyDump, StarSystem};

/// All projected relational rows for the `elite` PostgreSQL schema.
#[derive(Debug, Clone, Default)]
pub struct EliteRows {
    /// Rows for `elite.system`.
    pub systems: Vec<SystemRow>,
    /// Rows for `elite.body`.
    pub bodies: Vec<BodyRow>,
    /// Rows for `elite.body_timestamp`.
    pub body_timestamps: Vec<BodyTimestampRow>,
    /// Rows for `elite.body_parent`.
    pub body_parents: Vec<BodyParentRow>,
    /// Rows for `elite.body_signal`.
    pub body_signals: Vec<BodySignalRow>,
    /// Rows for `elite.body_belt_ring`.
    pub body_belt_rings: Vec<BodyBeltRingRow>,
    /// Rows for `elite.body_belt_ring_signal`.
    pub body_belt_ring_signals: Vec<BodyBeltRingSignalRow>,
    /// Rows for `elite.station`.
    pub stations: Vec<StationRow>,
    /// Rows for `elite.station_market`.
    pub station_markets: Vec<StationMarketRow>,
    /// Rows for `elite.station_market_commodity`.
    pub station_market_commodities: Vec<StationMarketCommodityRow>,
    /// Rows for `elite.station_shipyard`.
    pub station_shipyards: Vec<StationShipyardRow>,
    /// Rows for `elite.station_shipyard_ship`.
    pub station_shipyard_ships: Vec<StationShipyardShipRow>,
    /// Rows for `elite.station_outfitting`.
    pub station_outfittings: Vec<StationOutfittingRow>,
    /// Rows for `elite.station_outfitting_module`.
    pub station_outfitting_modules: Vec<StationOutfittingModuleRow>,
    /// Rows for `elite.faction`.
    pub factions: Vec<FactionRow>,
    /// Rows for `elite.faction_state`.
    pub faction_states: Vec<FactionStateRow>,
    /// Rows for `elite.system_controlling_faction`.
    pub system_controlling_factions: Vec<SystemControllingFactionRow>,
    /// Rows for `elite.system_controlling_faction_state`.
    pub system_controlling_faction_states: Vec<SystemControllingFactionStateRow>,
    /// Rows for `elite.system_power`.
    pub system_powers: Vec<SystemPowerRow>,
    /// Rows for `elite.power_conflict_progress`.
    pub power_conflict_progresses: Vec<PowerConflictProgressRow>,
    /// Rows for `elite.thargoid_war`.
    pub thargoid_wars: Vec<ThargoidWarRow>,
}

/// Errors raised while projecting hierarchical JSON models to relational rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionError {
    /// Value does not fit PostgreSQL signed bigint (`i64`).
    BigIntOverflow {
        /// Context describing the source field.
        field: &'static str,
        /// Actual value that overflowed.
        value: u64,
    },
    /// Value does not fit PostgreSQL integer (`i32`).
    IntOverflow {
        /// Context describing the source field.
        field: &'static str,
        /// Actual value that overflowed.
        value: u64,
    },
    /// Value does not fit PostgreSQL smallint (`i16`).
    SmallIntOverflow {
        /// Context describing the source field.
        field: &'static str,
        /// Actual value that overflowed.
        value: usize,
    },
}

impl fmt::Display for ProjectionError {
    /// Formats a human-readable projection error message.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectionError::BigIntOverflow { field, value } => {
                write!(f, "{field} value {value} exceeds PostgreSQL bigint range")
            }
            ProjectionError::IntOverflow { field, value } => {
                write!(f, "{field} value {value} exceeds PostgreSQL integer range")
            }
            ProjectionError::SmallIntOverflow { field, value } => {
                write!(f, "{field} value {value} exceeds PostgreSQL smallint range")
            }
        }
    }
}

impl std::error::Error for ProjectionError {}

/// Projects a full Spansh JSON dump into flat row sets matching the `elite` schema.
///
/// The projection is deterministic and allocates synthetic identifiers for `bigserial`
/// tables (`station`, `body_belt_ring`, market/outfitting/shipyard child rows, etc.) so
/// that foreign-key relationships are preserved in-memory before insertion.
pub fn project_galaxy_dump(dump: &GalaxyDump) -> Result<EliteRows, ProjectionError> {
    let mut projector = Projector::new();
    for system in dump {
        projector.project_system(system)?;
    }
    Ok(projector.into_rows())
}

/// Projects one `StarSystem` into flat row sets matching the `elite` schema.
///
/// This helper is intended for streaming ingestion pipelines where each parsed system
/// should be projected and inserted independently without materializing the full dump.
pub fn project_star_system(system: &StarSystem) -> Result<EliteRows, ProjectionError> {
    let mut projector = Projector::new();
    projector.project_system(system)?;
    Ok(projector.into_rows())
}

/// Stateful projector that keeps synthetic key counters.
#[derive(Debug, Default)]
pub struct Projector {
    rows: EliteRows,
    next_station_id: i64,
    next_belt_ring_id: i64,
    next_market_commodity_id: i64,
    next_shipyard_ship_id: i64,
    next_outfitting_module_id: i64,
    next_system_power_id: i64,
    next_power_conflict_progress_id: i64,
}

impl Projector {
    /// Creates a new projector with empty row buffers and zeroed synthetic counters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns all currently accumulated projected rows and clears internal buffers.
    ///
    /// Synthetic key counters are intentionally preserved so callers can repeatedly
    /// `project_system` + `take_rows` while keeping generated IDs globally unique
    /// within the projector lifetime.
    pub fn take_rows(&mut self) -> EliteRows {
        std::mem::take(&mut self.rows)
    }

    /// Consumes the projector and returns all accumulated projected rows.
    pub fn into_rows(self) -> EliteRows {
        self.rows
    }

    /// Projects one system and all nested objects into row vectors.
    pub fn project_system(&mut self, system: &StarSystem) -> Result<(), ProjectionError> {
        self.rows.systems.push(SystemRow {
            id64: EliteId64(system.id64),
            name: system.name.clone(),
            coord_x: system.coords.x,
            coord_y: system.coords.y,
            coord_z: system.coords.z,
            allegiance: system.allegiance.clone(),
            government: system.government.clone(),
            primary_economy: system.primary_economy.clone(),
            secondary_economy: system.secondary_economy.clone(),
            security: system.security.clone(),
            population: system.population,
            body_count: system.body_count,
            updated_at: utc_to_primitive(system.date),
            controlling_power: system.controlling_power.clone(),
            power_state: system.power_state.clone(),
            power_state_control_progress: system.power_state_control_progress,
            power_state_reinforcement: system.power_state_reinforcement,
            power_state_undermining: system.power_state_undermining,
            timestamps: system.timestamps.clone(),
        });

        self.project_factions(system);
        self.project_system_power(system)?;
        self.project_thargoid_war(system);

        for body in &system.bodies {
            self.project_body(system.id64, body)?;
            if let Some(stations) = &body.stations {
                for station in stations {
                    self.project_station(system.id64, Some(body.body_id), station)?;
                }
            }
        }

        if let Some(stations) = &system.stations {
            for station in stations {
                self.project_station(system.id64, None, station)?;
            }
        }

        Ok(())
    }

    /// Projects system-level faction collections and controlling faction rows.
    fn project_factions(&mut self, system: &StarSystem) {
        let mut existing_faction_names: HashSet<String> = HashSet::new();

        if let Some(factions) = &system.factions {
            for faction in factions {
                existing_faction_names.insert(faction.name.clone());
                self.project_faction(system.id64, faction);
            }
        }

        if let Some(controlling) = &system.controlling_faction {
            if !existing_faction_names.contains(&controlling.name) {
                self.project_faction(system.id64, controlling);
            }

            self.rows
                .system_controlling_factions
                .push(SystemControllingFactionRow {
                    system_id64: EliteId64(system.id64),
                    faction_name: controlling.name.clone(),
                    state: controlling.state.clone(),
                    allegiance: controlling.allegiance.clone(),
                    government: controlling.government.clone(),
                    influence: controlling.influence,
                });

            self.project_system_controlling_faction_states(system.id64, controlling);
        }
    }

    /// Projects one faction and all bucketed state rows.
    fn project_faction(&mut self, system_id64: u64, faction: &Faction) {
        self.rows.factions.push(FactionRow {
            system_id64: EliteId64(system_id64),
            name: faction.name.clone(),
            state: faction.state.clone(),
            allegiance: faction.allegiance.clone(),
            government: faction.government.clone(),
            influence: faction.influence,
        });

        self.project_faction_bucket_states(
            system_id64,
            &faction.name,
            FactionStateBucket::Active,
            faction.active_states.as_deref(),
        );
        self.project_faction_bucket_states(
            system_id64,
            &faction.name,
            FactionStateBucket::Pending,
            faction.pending_states.as_deref(),
        );
        self.project_faction_bucket_states(
            system_id64,
            &faction.name,
            FactionStateBucket::Recovering,
            faction.recovering_states.as_deref(),
        );
    }

    /// Projects faction state rows for a specific state bucket.
    fn project_faction_bucket_states(
        &mut self,
        system_id64: u64,
        faction_name: &str,
        bucket: FactionStateBucket,
        states: Option<&[crate::model::faction::FactionStateEntry]>,
    ) {
        if let Some(states) = states {
            for entry in states {
                if let Some(state) = entry.state.clone() {
                    self.rows.faction_states.push(FactionStateRow {
                        system_id64: EliteId64(system_id64),
                        faction_name: faction_name.to_owned(),
                        bucket: bucket.clone(),
                        state,
                        trend: entry.trend,
                    });
                }
            }
        }
    }

    /// Projects controlling-faction bucket states.
    fn project_system_controlling_faction_states(&mut self, system_id64: u64, faction: &Faction) {
        self.project_controlling_bucket_states(
            system_id64,
            FactionStateBucket::Active,
            faction.active_states.as_deref(),
        );
        self.project_controlling_bucket_states(
            system_id64,
            FactionStateBucket::Pending,
            faction.pending_states.as_deref(),
        );
        self.project_controlling_bucket_states(
            system_id64,
            FactionStateBucket::Recovering,
            faction.recovering_states.as_deref(),
        );
    }

    /// Projects controlling-faction state rows for a specific bucket.
    fn project_controlling_bucket_states(
        &mut self,
        system_id64: u64,
        bucket: FactionStateBucket,
        states: Option<&[crate::model::faction::FactionStateEntry]>,
    ) {
        if let Some(states) = states {
            for entry in states {
                if let Some(state) = entry.state.clone() {
                    self.rows
                        .system_controlling_faction_states
                        .push(SystemControllingFactionStateRow {
                            system_id64: EliteId64(system_id64),
                            bucket: bucket.clone(),
                            state,
                            trend: entry.trend,
                        });
                }
            }
        }
    }

    /// Projects powers and power conflict progress rows.
    fn project_system_power(&mut self, system: &StarSystem) -> Result<(), ProjectionError> {
        let mut power_set: HashSet<Option<PowerName>> = HashSet::new();

        if let Some(powers) = &system.powers {
            for power in powers {
                power_set.insert(power.clone());
            }
        }

        if let Some(power) = &system.controlling_power {
            power_set.insert(Some(power.clone()));
        }

        if let Some(progresses) = &system.power_conflict_progress {
            for progress in progresses {
                power_set.insert(progress.power.clone());
            }
        }

        for power in power_set {
            self.next_system_power_id += 1;
            self.rows.system_powers.push(SystemPowerRow {
                id: self.next_system_power_id,
                system_id64: EliteId64(system.id64),
                power,
            });
        }

        if let Some(progresses) = &system.power_conflict_progress {
            for progress in progresses {
                self.next_power_conflict_progress_id += 1;
                self.rows
                    .power_conflict_progresses
                    .push(PowerConflictProgressRow {
                        id: self.next_power_conflict_progress_id,
                        system_id64: EliteId64(system.id64),
                        power: progress.power.clone(),
                        progress: progress.progress,
                    });
            }
        }

        Ok(())
    }

    /// Projects an optional thargoid war record.
    fn project_thargoid_war(&mut self, system: &StarSystem) {
        if let Some(war) = &system.thargoid_war {
            self.rows.thargoid_wars.push(ThargoidWarRow {
                system_id64: EliteId64(system.id64),
                current_state: war.current_state.clone(),
                success_state: war.success_state.clone(),
                failure_state: war.failure_state.clone(),
                progress: war.progress,
                days_remaining: war.days_remaining,
                ports_remaining: war.ports_remaining,
                success_reached: war.success_reached,
            });
        }
    }

    /// Projects one body and all child rows related to that body.
    fn project_body(&mut self, system_id64: u64, body: &Body) -> Result<(), ProjectionError> {
        let age = match body.age {
            Some(value) => match u32::try_from(value) {
                Ok(age) => Some(age),
                Err(_) => bail!(ProjectionError::IntOverflow {
                    field: "body.age",
                    value,
                }),
            },
            None => None,
        };

        self.rows.bodies.push(BodyRow {
            system_id64: EliteId64(system_id64),
            body_id: EliteId64(body.body_id),
            id64: EliteId64(body.id64),
            name: body.name.clone(),
            update_time: utc_to_primitive(body.update_time),
            r#type: body.r#type.clone(),
            sub_type: body.sub_type.clone(),
            orbital_period: body.orbital_period,
            semi_major_axis: body.semi_major_axis,
            orbital_eccentricity: body.orbital_eccentricity,
            orbital_inclination: body.orbital_inclination,
            arg_of_periapsis: body.arg_of_periapsis,
            mean_anomaly: body.mean_anomaly,
            ascending_node: body.ascending_node,
            distance_to_arrival: body.distance_to_arrival,
            main_star: body.main_star,
            age,
            spectral_class: body.spectral_class.clone(),
            luminosity: body.luminosity.clone(),
            absolute_magnitude: body.absolute_magnitude,
            solar_masses: body.solar_masses,
            solar_radius: body.solar_radius,
            surface_temperature: body.surface_temperature,
            rotational_period: body.rotational_period,
            rotational_period_tidally_locked: body.rotational_period_tidally_locked,
            axial_tilt: body.axial_tilt,
            is_landable: body.is_landable,
            gravity: body.gravity,
            earth_masses: body.earth_masses,
            radius: body.radius,
            surface_pressure: body.surface_pressure,
            volcanism_type: body.volcanism_type.clone(),
            atmosphere_type: body.atmosphere_type.clone(),
            atmosphere_composition: body.atmosphere_composition.clone(),
            solid_composition: body.solid_composition.clone(),
            terraforming_state: body.terraforming_state.clone(),
            materials: body.materials.clone(),
            reserve_level: body.reserve_level.clone(),
        });

        if let Some(timestamps) = &body.timestamps {
            for (field_name, updated_at) in timestamps {
                self.rows.body_timestamps.push(BodyTimestampRow {
                    system_id64: EliteId64(system_id64),
                    body_id: EliteId64(body.body_id),
                    field_name: field_name.clone(),
                    updated_at: utc_to_primitive(*updated_at),
                });
            }
        }

        if let Some(parents) = &body.parents {
            let mut parent_order: usize = 0;
            for parent_map in parents {
                for (parent_type, parent_body_id) in parent_map {
                    self.rows.body_parents.push(BodyParentRow {
                        system_id64: EliteId64(system_id64),
                        body_id: EliteId64(body.body_id),
                        parent_order: to_i16("body.parent_order", parent_order)?,
                        parent_type: parent_type.clone(),
                        parent_body_id: EliteId64(*parent_body_id),
                    });
                    parent_order += 1;
                }
            }
        }

        self.project_body_signals(system_id64, body.body_id, body.signals.as_ref());
        self.project_rings_and_belts(system_id64, body)?;
        Ok(())
    }

    /// Projects a body-level signal row when any signal-related field is present.
    fn project_body_signals(&mut self, system_id64: u64, body_id: u64, signals: Option<&BodySignals>) {
        if let Some(signals) = signals {
            if signals.signals.is_some() || signals.update_time.is_some() || signals.genuses.is_some() {
                self.rows.body_signals.push(BodySignalRow {
                    system_id64: EliteId64(system_id64),
                    body_id: EliteId64(body_id),
                    signal_counts: signals.signals.clone(),
                    update_time: signals.update_time.map(utc_to_primitive),
                    genuses: signals.genuses.clone(),
                });
            }
        }
    }

    /// Projects ring and belt rows (and nested ring signal rows).
    fn project_rings_and_belts(&mut self, system_id64: u64, body: &Body) -> Result<(), ProjectionError> {
        if let Some(rings) = &body.rings {
            for ring in rings {
                self.project_belt_ring(system_id64, body.body_id, BeltRingKind::Ring, ring);
            }
        }

        if let Some(belts) = &body.belts {
            for belt in belts {
                self.project_belt_ring(system_id64, body.body_id, BeltRingKind::Belt, belt);
            }
        }

        Ok(())
    }

    /// Projects one ring or belt and its optional signal payload.
    fn project_belt_ring(&mut self, system_id64: u64, body_id: u64, kind: BeltRingKind, ring: &RingOrBelt) {
        self.next_belt_ring_id += 1;
        let belt_ring_id = self.next_belt_ring_id;

        self.rows.body_belt_rings.push(BodyBeltRingRow {
            id: belt_ring_id,
            system_id64: EliteId64(system_id64),
            body_id: EliteId64(body_id),
            kind,
            name: ring.name.clone(),
            r#type: ring.r#type.clone(),
            mass: ring.mass,
            inner_radius: ring.inner_radius,
            outer_radius: ring.outer_radius,
            id64: ring.id64.map(EliteId64),
        });

        if let Some(signals) = &ring.signals {
            self.rows.body_belt_ring_signals.push(BodyBeltRingSignalRow {
                belt_ring_id,
                signal_counts: signals.signals.clone(),
                update_time: utc_to_primitive(signals.update_time),
            });
        }
    }

    /// Projects one station and all optional nested station datasets.
    fn project_station(
        &mut self,
        system_id64: u64,
        body_id: Option<u64>,
        station: &Station,
    ) -> Result<(), ProjectionError> {
        self.next_station_id += 1;
        let station_id = self.next_station_id;

        self.rows.stations.push(StationRow {
            id: station_id,
            system_id64: EliteId64(system_id64),
            body_id: body_id.map(EliteId64),
            name: station.name.clone(),
            market_id: to_i64("station.market_id", station.market_id)?,
            update_time: utc_to_primitive(station.update_time),
            real_name: station.real_name.clone(),
            carrier_name: station.carrier_name.clone(),
            controlling_faction: station.controlling_faction.clone(),
            controlling_faction_state: station.controlling_faction_state.clone(),
            distance_to_arrival: station.distance_to_arrival,
            primary_economy: station.primary_economy.clone(),
            secondary_economy: station.secondary_economy.clone(),
            economies: station
                .economies
                .as_ref()
                .map(|m| m.iter().map(|(k, v)| (economy_label(k), *v)).collect::<BTreeMap<_, _>>()),
            allegiance: station.allegiance.clone(),
            government: station.government.clone(),
            services: station.services.clone(),
            r#type: station.r#type.clone(),
            state: station.state.clone(),
            latitude: station.latitude,
            longitude: station.longitude,
            landing_pad_large: station.landing_pads.as_ref().map(|pads| pads.large),
            landing_pad_medium: station.landing_pads.as_ref().map(|pads| pads.medium),
            landing_pad_small: station.landing_pads.as_ref().map(|pads| pads.small),
            carrier_docking_access: station.carrier_docking_access.clone(),
        });

        if let Some(market) = &station.market {
            self.rows.station_markets.push(StationMarketRow {
                station_id,
                prohibited_commodities: market.prohibited_commodities.clone(),
                update_time: utc_to_primitive(market.update_time),
            });

            for commodity in &market.commodities {
                self.next_market_commodity_id += 1;
                self.rows
                    .station_market_commodities
                    .push(StationMarketCommodityRow {
                        id: self.next_market_commodity_id,
                        station_id,
                        name: commodity.name.clone(),
                        symbol: commodity.symbol.clone(),
                        category: commodity.category.clone(),
                        commodity_id: commodity.commodity_id,
                        demand: commodity.demand,
                        supply: commodity.supply,
                        buy_price: commodity.buy_price,
                        sell_price: commodity.sell_price,
                    });
            }
        }

        if let Some(shipyard) = &station.shipyard {
            self.rows.station_shipyards.push(StationShipyardRow {
                station_id,
                update_time: utc_to_primitive(shipyard.update_time),
            });

            for ship in &shipyard.ships {
                self.next_shipyard_ship_id += 1;
                self.rows.station_shipyard_ships.push(StationShipyardShipRow {
                    id: self.next_shipyard_ship_id,
                    station_id,
                    name: ship.name.clone(),
                    symbol: ship.symbol.clone(),
                    ship_id: ship.ship_id,
                });
            }
        }

        if let Some(outfitting) = &station.outfitting {
            self.rows.station_outfittings.push(StationOutfittingRow {
                station_id,
                update_time: utc_to_primitive(outfitting.update_time),
            });

            for module in &outfitting.modules {
                self.next_outfitting_module_id += 1;
                self.rows
                    .station_outfitting_modules
                    .push(StationOutfittingModuleRow {
                        id: self.next_outfitting_module_id,
                        station_id,
                        name: module.name.clone(),
                        symbol: module.symbol.clone(),
                        module_id: module.module_id,
                        class: module.class,
                        rating: module.rating.clone(),
                        category: module.category.clone(),
                        ship: module.ship.clone(),
                    });
            }
        }

        Ok(())
    }
}

/// Converts `UtcDateTime` to `PrimitiveDateTime` by discarding the implied UTC marker.
///
/// The schema stores all timestamps as `timestamp without time zone`, so the UTC
/// assumption is captured by the application layer rather than the column type.
fn utc_to_primitive(dt: time::UtcDateTime) -> time::PrimitiveDateTime {
    time::PrimitiveDateTime::new(dt.date(), dt.time())
}

/// Converts an economy enum to the canonical dump/database label.
fn economy_label(value: &Economy) -> String {
    match value {
        Economy::Agriculture => "Agriculture",
        Economy::Colony => "Colony",
        Economy::Extraction => "Extraction",
        Economy::HighTech => "High Tech",
        Economy::Industrial => "Industrial",
        Economy::Military => "Military",
        Economy::None => "None",
        Economy::Prison => "Prison",
        Economy::PrivateEnterprise => "Private Enterprise",
        Economy::Refinery => "Refinery",
        Economy::Repair => "Repair",
        Economy::Rescue => "Rescue",
        Economy::Service => "Service",
        Economy::Terraforming => "Terraforming",
        Economy::Tourism => "Tourism",
    }
    .to_string()
}

/// Converts `u64` to `i64` with contextual overflow reporting.
fn to_i64(field: &'static str, value: u64) -> Result<i64, ProjectionError> {
    match i64::try_from(value) {
        Ok(converted) => Ok(converted),
        Err(_) => bail!(ProjectionError::BigIntOverflow { field, value }),
    }
}

/// Converts `usize` to `i16` with contextual overflow reporting.
fn to_i16(field: &'static str, value: usize) -> Result<i16, ProjectionError> {
    match i16::try_from(value) {
        Ok(converted) => Ok(converted),
        Err(_) => bail!(ProjectionError::SmallIntOverflow { field, value }),
    }
}

#[cfg(test)]
mod tests {
    use super::{EliteId64, Projector, project_star_system};
    use crate::model::system::StarSystem;

    /// Builds a minimal `StarSystem` fixture with one synthetic power association.
    fn build_minimal_system_with_null_power(id64: u64, name: &str) -> StarSystem {
        let json = format!(
            concat!(
                "{{",
                "\"id64\":{id64},",
                "\"name\":\"{name}\",",
                "\"coords\":{{\"x\":0.0,\"y\":0.0,\"z\":0.0}},",
                "\"date\":\"2026-01-01 00:00:00+00\",",
                "\"bodies\":[],",
                "\"powers\":[null]",
                "}}"
            ),
            id64 = id64,
            name = name
        );

        serde_json::from_str::<StarSystem>(&json)
            .expect("minimal star system fixture should deserialize")
    }

    /// Verifies one-shot projection works for a single streamed `StarSystem` value.
    #[test]
    fn projects_single_system_via_helper() {
        let system = build_minimal_system_with_null_power(100, "Sol");

        let rows = project_star_system(&system).expect("single-system projection should succeed");

        assert_eq!(rows.systems.len(), 1, "one system row is expected");
        assert_eq!(rows.systems[0].id64, EliteId64(100), "projected system id should match input");
        assert_eq!(rows.system_powers.len(), 1, "one power row is expected");
    }

    /// Verifies drained batches preserve synthetic key continuity in streaming mode.
    #[test]
    fn take_rows_preserves_generated_id_counters() {
        let first = build_minimal_system_with_null_power(1, "First");
        let second = build_minimal_system_with_null_power(2, "Second");

        let mut projector = Projector::new();

        projector
            .project_system(&first)
            .expect("first system projection should succeed");
        let first_rows = projector.take_rows();
        assert_eq!(
            first_rows.system_powers[0].id, 1,
            "first generated power row id should start at 1"
        );

        projector
            .project_system(&second)
            .expect("second system projection should succeed");
        let second_rows = projector.take_rows();
        assert_eq!(
            second_rows.system_powers[0].id, 2,
            "counter should continue after draining previous rows"
        );
    }
}





