use crate::dao::projection::{EliteRows, Projector};
use crate::ingester_conf::IngesterConfig;
use crate::model::system::StarSystem;
use exn::{Result, ResultExt};
use postgres::{Client, Config, NoTls, Transaction};
use serde_json::Value as JsonValue;

#[derive(Debug)]
pub struct DaoError {
    kind: DaoErrorKind,
    message: String,
    failed_system: Option<StarSystem>,
}

#[derive(Debug)]
pub enum DaoErrorKind {
    ProjectionError,
    PostgresError,
}

impl std::error::Error for DaoError {}
impl std::fmt::Display for DaoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.failed_system {
            Some(system) => write!(
                f,
                "DAO error ({:?}): {} [system id64: {:?}]",
                self.kind,
                self.message,
                system.id64
            ),
            None => write!(f, "DAO error ({:?}): {}", self.kind, self.message),
        }
    }
}

pub struct SystemDao {
    client: Client,
    projector: Projector,
}

impl SystemDao {
    /// Creates a DAO instance with a live PostgreSQL connection.
    pub fn new(ingeter_config: &IngesterConfig) -> Result<Self, DaoError> {
        let mut pg_conf: Config = Config::new();
        pg_conf
            .user(&ingeter_config.db_user)
            .password(&ingeter_config.db_password)
            .host(&ingeter_config.db_host)
            .application_name("elite");

        let client = pg_conf.connect(NoTls).or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to connect to the database".to_string(),
            failed_system: None,
        })?;

        Ok(SystemDao {
            client,
            projector: Projector::new(),
        })
    }

    /// Projects and inserts one `StarSystem` in a single transaction.
    ///
    /// Existing rows for the same system id are removed first (`ON DELETE CASCADE`
    /// cleans children), then all projected rows are inserted again in a deterministic
    /// order that satisfies foreign-key dependencies.
    pub fn insert(&mut self, model: &StarSystem) -> Result<(), DaoError> {
        self.projector.project_system(model).or_raise(|| DaoError {
            kind: DaoErrorKind::ProjectionError,
            message: "Failed to project system".to_string(),
            failed_system: Some(model.clone()),
        })?;

        let rows = self.projector.take_rows();

        let mut tx = self.client.transaction().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to start transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        SystemDao::write(&mut tx, rows, model)?;

        tx.commit().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to commit transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        Ok(())
    }

    /// Writes all projected row sets to PostgreSQL.
    fn write(tx: &mut Transaction, rows: EliteRows, model: &StarSystem) -> Result<(), DaoError> {
        Self::write_system_and_factions(tx, &rows, model)?;
        Self::write_powers_and_war(tx, &rows, model)?;
        Self::write_bodies(tx, &rows, model)?;
        Self::write_stations(tx, &rows, model)?;
        Ok(())
    }

    /// Writes system and faction data including faction states and controlling faction information.
    ///
    /// Writes: systems, factions, faction_states, system_controlling_factions,
    /// system_controlling_faction_states.
    fn write_system_and_factions(
        tx: &mut Transaction,
        rows: &EliteRows,
        model: &StarSystem,
    ) -> Result<(), DaoError> {
        // Write systems (root entity)
        for row in &rows.systems {
            let timestamps_json = row.timestamps.as_ref().map(|ts| {
                let mut map = serde_json::Map::new();
                for (k, v) in ts {
                    map.insert(k.clone(), JsonValue::String(v.clone()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            tx.execute("INSERT INTO elite.system (id64, name, coord_x, coord_y, coord_z, allegiance, government,
                          primary_economy, secondary_economy, security, population, body_count, updated_at,
                          controlling_power, power_state, power_state_control_progress, power_state_reinforcement,
                          power_state_undermining, timestamps)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
ON CONFLICT (id64) DO UPDATE SET name                         = EXCLUDED.name,
                                 coord_x                      = EXCLUDED.coord_x,
                                 coord_y                      = EXCLUDED.coord_y,
                                 coord_z                      = EXCLUDED.coord_z,
                                 allegiance                   = EXCLUDED.allegiance,
                                 government                   = EXCLUDED.government,
                                 primary_economy              = EXCLUDED.primary_economy,
                                 secondary_economy            = EXCLUDED.secondary_economy,
                                 security                     = EXCLUDED.security,
                                 population                   = EXCLUDED.population,
                                 body_count                   = EXCLUDED.body_count,
                                 updated_at                   = EXCLUDED.updated_at,
                                 controlling_power            = EXCLUDED.controlling_power,
                                 power_state                  = EXCLUDED.power_state,
                                 power_state_control_progress = EXCLUDED.power_state_control_progress,
                                 power_state_reinforcement    = EXCLUDED.power_state_reinforcement,
                                 power_state_undermining      = EXCLUDED.power_state_undermining,
                                 timestamps                   = EXCLUDED.timestamps",
                &[
                    &row.id64,
                    &row.name,
                    &row.coord_x,
                    &row.coord_y,
                    &row.coord_z,
                    &row.allegiance,
                    &row.government,
                    &row.primary_economy,
                    &row.secondary_economy,
                    &row.security,
                    &row.population.map(|v| v as i64),
                    &row.body_count.map(|v| v as i32),
                    &row.updated_at,
                    &row.controlling_power,
                    &row.power_state,
                    &row.power_state_control_progress,
                    &row.power_state_reinforcement,
                    &row.power_state_undermining,
                    &timestamps_json,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert system".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write factions
        for row in &rows.factions {
            tx.execute(
                "INSERT INTO elite.faction (system_id64, name, state, allegiance, government, influence) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (system_id64, name) DO UPDATE SET \
                 state = EXCLUDED.state, allegiance = EXCLUDED.allegiance, government = EXCLUDED.government, \
                 influence = EXCLUDED.influence",
                &[
                    &row.system_id64,
                    &row.name,
                    &row.state,
                    &row.allegiance,
                    &row.government,
                    &row.influence,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert faction".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write faction states
        for row in &rows.faction_states {
            tx.execute(
                "INSERT INTO elite.local_faction_state (system_id64, faction_name, bucket, state, trend) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (system_id64, faction_name, bucket, state) DO UPDATE SET \
                 trend = EXCLUDED.trend",
                &[
                    &row.system_id64,
                    &row.faction_name,
                    &row.bucket,
                    &row.state,
                    &row.trend,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert faction state".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write system controlling faction
        for row in &rows.system_controlling_factions {
            tx.execute(
                "INSERT INTO elite.system_controlling_faction (system_id64, faction_name, state, allegiance, government, influence)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (system_id64) DO UPDATE SET
                 faction_name = EXCLUDED.faction_name, state = EXCLUDED.state, allegiance = EXCLUDED.allegiance,
                 government = EXCLUDED.government, influence = EXCLUDED.influence",
                &[
                    &row.system_id64,
                    &row.faction_name,
                    &row.state,
                    &row.allegiance,
                    &row.government,
                    &row.influence,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert system controlling faction".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write system controlling faction states
        for row in &rows.system_controlling_faction_states {
            tx.execute(
                "INSERT INTO elite.system_controlling_faction_state (system_id64, bucket, state, trend) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (system_id64, bucket, state) DO UPDATE SET \
                 trend = EXCLUDED.trend",
                &[
                    &row.system_id64,
                    &row.bucket,
                    &row.state,
                    &row.trend,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert system controlling faction state".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        Ok(())
    }

    /// Writes power and thargoid war data.
    ///
    /// Writes: system_powers, power_conflict_progresses, thargoid_wars.
    fn write_powers_and_war(
        tx: &mut Transaction,
        rows: &EliteRows,
        model: &StarSystem,
    ) -> Result<(), DaoError> {
        // Write system powers
        for row in &rows.system_powers {
            tx.execute(
                "INSERT INTO elite.system_power (system_id64, power) VALUES ($1, $2) \
                 ON CONFLICT (system_id64, power) DO UPDATE SET power = EXCLUDED.power",
                &[&row.system_id64, &row.power],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert system power".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write power conflict progress
        for row in &rows.power_conflict_progresses {
            tx.execute(
                "INSERT INTO elite.power_conflict_progress (system_id64, power, progress) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (system_id64, power) DO UPDATE SET progress = EXCLUDED.progress",
                &[&row.system_id64, &row.power, &row.progress],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert power conflict progress".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write thargoid war
        for row in &rows.thargoid_wars {
            tx.execute(
                "INSERT INTO elite.thargoid_war (system_id64, current_state, success_state, failure_state, \
                 progress, days_remaining, ports_remaining, success_reached) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
                 ON CONFLICT (system_id64) DO UPDATE SET \
                 current_state = EXCLUDED.current_state, success_state = EXCLUDED.success_state, \
                 failure_state = EXCLUDED.failure_state, progress = EXCLUDED.progress, \
                 days_remaining = EXCLUDED.days_remaining, ports_remaining = EXCLUDED.ports_remaining, \
                 success_reached = EXCLUDED.success_reached",
                &[
                    &row.system_id64,
                    &row.current_state,
                    &row.success_state,
                    &row.failure_state,
                    &row.progress,
                    &row.days_remaining,
                    &row.ports_remaining,
                    &row.success_reached,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert thargoid war".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        Ok(())
    }

    /// Writes body and related data.
    ///
    /// Writes: bodies, body_timestamps, body_parents, body_signals, body_belt_rings,
    /// body_belt_ring_signals.
    fn write_bodies(
        tx: &mut Transaction,
        rows: &EliteRows,
        model: &StarSystem,
    ) -> Result<(), DaoError> {
        // Write bodies
        for row in &rows.bodies {
            let atmosphere_composition = row.atmosphere_composition.as_ref().map(|m| {
                let mut map = serde_json::Map::new();
                for (k, v) in m {
                    map.insert(k.clone(), JsonValue::String(v.to_string()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            let solid_composition = row.solid_composition.as_ref().map(|m| {
                let mut map = serde_json::Map::new();
                for (k, v) in m {
                    map.insert(k.clone(), JsonValue::String(v.to_string()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            let materials = row.materials.as_ref().map(|m| {
                let mut map = serde_json::Map::new();
                for (k, v) in m {
                    map.insert(k.clone(), JsonValue::String(v.to_string()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            tx.execute(
                "INSERT INTO elite.body (system_id64, body_id, id64, name, update_time, type, sub_type, \
                 orbital_period, semi_major_axis, orbital_eccentricity, orbital_inclination, arg_of_periapsis, \
                 mean_anomaly, ascending_node, distance_to_arrival, main_star, age, spectral_class, luminosity, \
                 absolute_magnitude, solar_masses, solar_radius, surface_temperature, rotational_period, \
                 rotational_period_tidally_locked, axial_tilt, is_landable, gravity, earth_masses, radius, \
                 surface_pressure, volcanism_type, atmosphere_type, atmosphere_composition, solid_composition, \
                 terraforming_state, materials, reserve_level) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28, $29, $30, $31, $32, $33, $34, $35, $36, $37, $38) \
                 ON CONFLICT (system_id64, body_id) DO UPDATE SET \
                 id64 = EXCLUDED.id64, name = EXCLUDED.name, update_time = EXCLUDED.update_time, \
                 type = EXCLUDED.type, sub_type = EXCLUDED.sub_type, orbital_period = EXCLUDED.orbital_period, \
                 semi_major_axis = EXCLUDED.semi_major_axis, orbital_eccentricity = EXCLUDED.orbital_eccentricity, \
                 orbital_inclination = EXCLUDED.orbital_inclination, arg_of_periapsis = EXCLUDED.arg_of_periapsis, \
                 mean_anomaly = EXCLUDED.mean_anomaly, ascending_node = EXCLUDED.ascending_node, \
                 distance_to_arrival = EXCLUDED.distance_to_arrival, main_star = EXCLUDED.main_star, \
                 age = EXCLUDED.age, spectral_class = EXCLUDED.spectral_class, luminosity = EXCLUDED.luminosity, \
                 absolute_magnitude = EXCLUDED.absolute_magnitude, solar_masses = EXCLUDED.solar_masses, \
                 solar_radius = EXCLUDED.solar_radius, surface_temperature = EXCLUDED.surface_temperature, \
                 rotational_period = EXCLUDED.rotational_period, rotational_period_tidally_locked = EXCLUDED.rotational_period_tidally_locked, \
                 axial_tilt = EXCLUDED.axial_tilt, is_landable = EXCLUDED.is_landable, gravity = EXCLUDED.gravity, \
                 earth_masses = EXCLUDED.earth_masses, radius = EXCLUDED.radius, surface_pressure = EXCLUDED.surface_pressure, \
                 volcanism_type = EXCLUDED.volcanism_type, atmosphere_type = EXCLUDED.atmosphere_type, \
                 atmosphere_composition = EXCLUDED.atmosphere_composition, solid_composition = EXCLUDED.solid_composition, \
                 terraforming_state = EXCLUDED.terraforming_state, materials = EXCLUDED.materials, \
                 reserve_level = EXCLUDED.reserve_level",
                &[
                    &row.system_id64,
                    &row.body_id,
                    &row.id64,
                    &row.name,
                    &row.update_time,
                    &row.r#type,
                    &row.sub_type,
                    &row.orbital_period,
                    &row.semi_major_axis,
                    &row.orbital_eccentricity,
                    &row.orbital_inclination,
                    &row.arg_of_periapsis,
                    &row.mean_anomaly,
                    &row.ascending_node,
                    &row.distance_to_arrival,
                    &row.main_star,
                    &row.age,
                    &row.spectral_class,
                    &row.luminosity,
                    &row.absolute_magnitude,
                    &row.solar_masses,
                    &row.solar_radius,
                    &row.surface_temperature,
                    &row.rotational_period,
                    &row.rotational_period_tidally_locked,
                    &row.axial_tilt,
                    &row.is_landable,
                    &row.gravity,
                    &row.earth_masses,
                    &row.radius,
                    &row.surface_pressure,
                    &row.volcanism_type,
                    &row.atmosphere_type,
                    &atmosphere_composition,
                    &solid_composition,
                    &row.terraforming_state,
                    &materials,
                    &row.reserve_level,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write body timestamps
        for row in &rows.body_timestamps {
            tx.execute(
                "INSERT INTO elite.body_timestamp (system_id64, body_id, field_name, updated_at) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (system_id64, body_id, field_name) DO UPDATE SET \
                 updated_at = EXCLUDED.updated_at",
                &[&row.system_id64, &row.body_id, &row.field_name, &row.updated_at],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body timestamp".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write body parents
        for row in &rows.body_parents {
            tx.execute(
                "INSERT INTO elite.body_parent (system_id64, body_id, parent_order, parent_type, parent_body_id) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (system_id64, body_id, parent_order) DO UPDATE SET \
                 parent_type = EXCLUDED.parent_type, parent_body_id = EXCLUDED.parent_body_id",
                &[
                    &row.system_id64,
                    &row.body_id,
                    &row.parent_order,
                    &row.parent_type,
                    &row.parent_body_id,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body parent".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write body signals
        for row in &rows.body_signals {
            let signal_counts = row.signal_counts.as_ref().map(|m| {
                let mut map = serde_json::Map::new();
                for (k, v) in m {
                    map.insert(k.clone(), JsonValue::Number((*v as u64).into()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            tx.execute(
                "INSERT INTO elite.body_signal (system_id64, body_id, signal_counts, update_time, genuses) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (system_id64, body_id) DO UPDATE SET \
                 signal_counts = EXCLUDED.signal_counts, update_time = EXCLUDED.update_time, \
                 genuses = EXCLUDED.genuses",
                &[
                    &row.system_id64,
                    &row.body_id,
                    &signal_counts,
                    &row.update_time,
                    &row.genuses,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body signal".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write body belt/ring records
        for row in &rows.body_belt_rings {
            tx.execute(
                "INSERT INTO elite.body_belt_ring (system_id64, body_id, kind, name, type, mass, inner_radius, outer_radius, id64) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
                 ON CONFLICT (system_id64, body_id, kind, name) DO UPDATE SET \
                 type = EXCLUDED.type, mass = EXCLUDED.mass, inner_radius = EXCLUDED.inner_radius, \
                 outer_radius = EXCLUDED.outer_radius, id64 = EXCLUDED.id64",
                &[
                    &row.system_id64,
                    &row.body_id,
                    &row.kind,
                    &row.name,
                    &row.r#type,
                    &row.mass,
                    &row.inner_radius,
                    &row.outer_radius,
                    &row.id64,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body belt ring".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write body belt/ring signals
        for row in &rows.body_belt_ring_signals {
            let signal_counts = {
                let mut map = serde_json::Map::new();
                for (k, v) in &row.signal_counts {
                    map.insert(k.clone(), JsonValue::Number((*v as u64).into()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            };

            tx.execute(
                "INSERT INTO elite.body_belt_ring_signal (belt_ring_id, signal_counts, update_time) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (belt_ring_id) DO UPDATE SET \
                 signal_counts = EXCLUDED.signal_counts, update_time = EXCLUDED.update_time",
                &[&row.belt_ring_id, &signal_counts, &row.update_time],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert body belt ring signal".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        Ok(())
    }

    /// Writes station and related data.
    ///
    /// Writes: stations, station_markets, station_market_commodities, station_shipyards,
    /// station_shipyard_ships, station_outfittings, station_outfitting_modules.
    fn write_stations(
        tx: &mut Transaction,
        rows: &EliteRows,
        model: &StarSystem,
    ) -> Result<(), DaoError> {
        // Write stations
        for row in &rows.stations {
            let economies = row.economies.as_ref().map(|m| {
                let mut map = serde_json::Map::new();
                for (k, v) in m {
                    map.insert(k.clone(), JsonValue::String(v.to_string()));
                }
                serde_json::to_string(&JsonValue::Object(map)).unwrap()
            });

            tx.execute(
                "INSERT INTO elite.station (system_id64, body_id, name, market_id, update_time, real_name, \
                 carrier_name, controlling_faction, controlling_faction_state, distance_to_arrival, \
                 primary_economy, secondary_economy, economies, allegiance, government, services, type, \
                 state, latitude, longitude, landing_pad_large, landing_pad_medium, landing_pad_small, \
                 carrier_docking_access) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24) \
                 ON CONFLICT (system_id64, body_id, market_id) DO UPDATE SET \
                 name = EXCLUDED.name, update_time = EXCLUDED.update_time, real_name = EXCLUDED.real_name, \
                 carrier_name = EXCLUDED.carrier_name, controlling_faction = EXCLUDED.controlling_faction, \
                 controlling_faction_state = EXCLUDED.controlling_faction_state, distance_to_arrival = EXCLUDED.distance_to_arrival, \
                 primary_economy = EXCLUDED.primary_economy, secondary_economy = EXCLUDED.secondary_economy, \
                 economies = EXCLUDED.economies, allegiance = EXCLUDED.allegiance, government = EXCLUDED.government, \
                 services = EXCLUDED.services, type = EXCLUDED.type, state = EXCLUDED.state, \
                 latitude = EXCLUDED.latitude, longitude = EXCLUDED.longitude, landing_pad_large = EXCLUDED.landing_pad_large, \
                 landing_pad_medium = EXCLUDED.landing_pad_medium, landing_pad_small = EXCLUDED.landing_pad_small, \
                 carrier_docking_access = EXCLUDED.carrier_docking_access",
                &[
                    &row.system_id64,
                    &row.body_id,
                    &row.name,
                    &row.market_id,
                    &row.update_time,
                    &row.real_name,
                    &row.carrier_name,
                    &row.controlling_faction,
                    &row.controlling_faction_state,
                    &row.distance_to_arrival,
                    &row.primary_economy,
                    &row.secondary_economy,
                    &economies,
                    &row.allegiance,
                    &row.government,
                    &row.services,
                    &row.r#type,
                    &row.state,
                    &row.latitude,
                    &row.longitude,
                    &row.landing_pad_large,
                    &row.landing_pad_medium,
                    &row.landing_pad_small,
                    &row.carrier_docking_access,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station markets
        for row in &rows.station_markets {
            tx.execute(
                "INSERT INTO elite.station_market (station_id, prohibited_commodities, update_time) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (station_id) DO UPDATE SET \
                 prohibited_commodities = EXCLUDED.prohibited_commodities, update_time = EXCLUDED.update_time",
                &[&row.station_id, &row.prohibited_commodities, &row.update_time],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station market".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station market commodities
        for row in &rows.station_market_commodities {
            tx.execute(
                "INSERT INTO elite.station_market_commodity (station_id, name, symbol, category, \
                 commodity_id, demand, supply, buy_price, sell_price) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
                 ON CONFLICT (station_id, commodity_id) DO UPDATE SET \
                 name = EXCLUDED.name, symbol = EXCLUDED.symbol, category = EXCLUDED.category, \
                 demand = EXCLUDED.demand, supply = EXCLUDED.supply, buy_price = EXCLUDED.buy_price, \
                 sell_price = EXCLUDED.sell_price",
                &[
                    &row.station_id,
                    &row.name,
                    &row.symbol,
                    &row.category,
                    &row.commodity_id,
                    &(row.demand as i32),
                    &(row.supply as i32),
                    &(row.buy_price as i32),
                    &(row.sell_price as i32),
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station market commodity".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station shipyards
        for row in &rows.station_shipyards {
            tx.execute(
                "INSERT INTO elite.station_shipyard (station_id, update_time) \
                 VALUES ($1, $2) \
                 ON CONFLICT (station_id) DO UPDATE SET \
                 update_time = EXCLUDED.update_time",
                &[&row.station_id, &row.update_time],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station shipyard".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station shipyard ships
        for row in &rows.station_shipyard_ships {
            tx.execute(
                "INSERT INTO elite.station_shipyard_ship (station_id, name, symbol, ship_id) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (station_id, ship_id) DO UPDATE SET \
                 name = EXCLUDED.name, symbol = EXCLUDED.symbol",
                &[&row.station_id, &row.name, &row.symbol, &row.ship_id],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station shipyard ship".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station outfittings
        for row in &rows.station_outfittings {
            tx.execute(
                "INSERT INTO elite.station_outfitting (station_id, update_time) \
                 VALUES ($1, $2) \
                 ON CONFLICT (station_id) DO UPDATE SET \
                 update_time = EXCLUDED.update_time",
                &[&row.station_id, &row.update_time],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station outfitting".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        // Write station outfitting modules
        for row in &rows.station_outfitting_modules {
            tx.execute(
                "INSERT INTO elite.station_outfitting_module (station_id, name, symbol, module_id, class, \
                 rating, category, ship) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
                 ON CONFLICT (station_id, module_id) DO UPDATE SET \
                 name = EXCLUDED.name, symbol = EXCLUDED.symbol, class = EXCLUDED.class, \
                 rating = EXCLUDED.rating, category = EXCLUDED.category, ship = EXCLUDED.ship",
                &[
                    &row.station_id,
                    &row.name,
                    &row.symbol,
                    &row.module_id,
                    &row.class,
                    &row.rating,
                    &row.category,
                    &row.ship,
                ],
            ).or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to upsert station outfitting module".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        Ok(())
    }
}
