use crate::dao::projection::{EliteRows, Projector};
use crate::ingester_conf::IngesterConfig;
use crate::model::Numeric;
use crate::model::system::StarSystem;
use exn::{Result, ResultExt};
use postgres::{Client, Config, NoTls, Transaction};
use serde::Serialize;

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
        write!(f, "DAO error: {:?}", self)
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
    ///
    /// Enum fields are written as text and explicitly cast to PostgreSQL enum types,
    /// which prevents mismatches between Rust type names and SQL enum labels.
    fn write(tx: &mut Transaction, rows: EliteRows, model: &StarSystem) -> Result<(), DaoError> {
        // Replace the full system graph atomically to keep child rows in sync with input.
        tx.execute(
            "delete from elite.system where id64 = $1::elite.u64",
            &[&model.id64.to_string()],
        )
        .or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to delete existing system graph".to_string(),
            failed_system: Some(model.clone()),
        })?;

        for row in rows.systems {
            let allegiance = Self::optional_enum_label(row.allegiance.as_ref(), "system.allegiance", model)?;
            let government = Self::optional_enum_label(row.government.as_ref(), "system.government", model)?;
            let primary_economy = Self::optional_enum_label(
                row.primary_economy.as_ref(),
                "system.primary_economy",
                model,
            )?;
            let secondary_economy = Self::optional_enum_label(
                row.secondary_economy.as_ref(),
                "system.secondary_economy",
                model,
            )?;
            let security = Self::optional_enum_label(row.security.as_ref(), "system.security", model)?;
            let controlling_power = Self::optional_enum_label(
                row.controlling_power.as_ref(),
                "system.controlling_power",
                model,
            )?;
            let power_state = Self::optional_enum_label(row.power_state.as_ref(), "system.power_state", model)?;

            let population = row.population.map(|value| value.to_string());
            let body_count = row.body_count.map(|value| value as i32);
            let power_state_control_progress = Self::optional_numeric_to_string(row.power_state_control_progress);
            let power_state_reinforcement = Self::optional_numeric_to_string(row.power_state_reinforcement);
            let power_state_undermining = Self::optional_numeric_to_string(row.power_state_undermining);
            let timestamps = Self::optional_json_to_string(row.timestamps.as_ref(), "system.timestamps", model)?;

            tx.execute(
                "insert into elite.system (id64, name, coord_x, coord_y, coord_z, allegiance, government, primary_economy, secondary_economy, security, population, body_count, updated_at, controlling_power, power_state, power_state_control_progress, power_state_reinforcement, power_state_undermining, timestamps)
                 values ($1::elite.u64, $2, $3, $4, $5, $6::elite.allegiance_enum, $7::elite.government_enum, $8::elite.economy_enum, $9::elite.economy_enum, $10::elite.security_enum, $11::bigint, $12::integer, $13::timestamp, $14::elite.power_name_enum, $15::elite.power_state_enum, $16::numeric, $17::numeric, $18::numeric, $19::jsonb)",
                &[
                    &row.id64.to_string(),
                    &row.name,
                    &row.coord_x,
                    &row.coord_y,
                    &row.coord_z,
                    &allegiance,
                    &government,
                    &primary_economy,
                    &secondary_economy,
                    &security,
                    &population,
                    &body_count,
                    &row.updated_at,
                    &controlling_power,
                    &power_state,
                    &power_state_control_progress,
                    &power_state_reinforcement,
                    &power_state_undermining,
                    &timestamps,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: format!("Failed to insert system {}", row.id64),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.factions {
            let state = Self::optional_enum_label(row.state.as_ref(), "faction.state", model)?;
            let allegiance = Self::optional_enum_label(row.allegiance.as_ref(), "faction.allegiance", model)?;
            let government = Self::optional_enum_label(row.government.as_ref(), "faction.government", model)?;
            let influence = Self::optional_numeric_to_string(row.influence);

            tx.execute(
                "insert into elite.faction (system_id64, name, state, allegiance, government, influence)
                 values ($1::elite.u64, $2, $3::elite.faction_state_enum, $4::elite.allegiance_enum, $5::elite.government_enum, $6::numeric)",
                &[&row.system_id64.to_string(), &row.name, &state, &allegiance, &government, &influence],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: format!("Failed to insert faction '{}'", row.name),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.faction_states {
            let state = Self::enum_label(&row.state, "faction_state.state", model)?;
            let bucket = Self::enum_label(&row.bucket, "faction_state.bucket", model)?;
            let trend = Self::optional_numeric_to_string(row.trend);

            tx.execute(
                "insert into elite.faction_state (system_id64, faction_name, bucket, state, trend)
                 values ($1::elite.u64, $2, $3::elite.faction_state_bucket_enum, $4::elite.faction_state_enum, $5::numeric)",
                &[&row.system_id64.to_string(), &row.faction_name, &bucket, &state, &trend],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: format!("Failed to insert faction_state for '{}'", row.faction_name),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.system_controlling_factions {
            let state = Self::optional_enum_label(
                row.state.as_ref(),
                "system_controlling_faction.state",
                model,
            )?;
            let allegiance = Self::optional_enum_label(
                row.allegiance.as_ref(),
                "system_controlling_faction.allegiance",
                model,
            )?;
            let government = Self::optional_enum_label(
                row.government.as_ref(),
                "system_controlling_faction.government",
                model,
            )?;
            let influence = Self::optional_numeric_to_string(row.influence);

            tx.execute(
                "insert into elite.system_controlling_faction (system_id64, faction_name, state, allegiance, government, influence)
                 values ($1::elite.u64, $2, $3::elite.faction_state_enum, $4::elite.allegiance_enum, $5::elite.government_enum, $6::numeric)",
                &[&row.system_id64.to_string(), &row.faction_name, &state, &allegiance, &government, &influence],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert system_controlling_faction".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.system_controlling_faction_states {
            let bucket = Self::enum_label(
                &row.bucket,
                "system_controlling_faction_state.bucket",
                model,
            )?;
            let state = Self::enum_label(
                &row.state,
                "system_controlling_faction_state.state",
                model,
            )?;
            let trend = Self::optional_numeric_to_string(row.trend);

            tx.execute(
                "insert into elite.system_controlling_faction_state (system_id64, bucket, state, trend)
                 values ($1::elite.u64, $2::elite.faction_state_bucket_enum, $3::elite.faction_state_enum, $4::numeric)",
                &[&row.system_id64.to_string(), &bucket, &state, &trend],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert system_controlling_faction_state".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.bodies {
            let body_type = Self::optional_enum_label(row.r#type.as_ref(), "body.type", model)?;
            let sub_type = Self::optional_enum_label(row.sub_type.as_ref(), "body.sub_type", model)?;
            let spectral_class =
                Self::optional_enum_label(row.spectral_class.as_ref(), "body.spectral_class", model)?;
            let luminosity = Self::optional_enum_label(row.luminosity.as_ref(), "body.luminosity", model)?;
            let volcanism_type =
                Self::optional_enum_label(row.volcanism_type.as_ref(), "body.volcanism_type", model)?;
            let atmosphere_type =
                Self::optional_enum_label(row.atmosphere_type.as_ref(), "body.atmosphere_type", model)?;
            let terraforming_state = Self::optional_enum_label(
                row.terraforming_state.as_ref(),
                "body.terraforming_state",
                model,
            )?;
            let reserve_level = Self::optional_enum_label(row.reserve_level.as_ref(), "body.reserve_level", model)?;

            let orbital_period = Self::optional_numeric_to_string(row.orbital_period);
            let semi_major_axis = Self::optional_numeric_to_string(row.semi_major_axis);
            let orbital_eccentricity = Self::optional_numeric_to_string(row.orbital_eccentricity);
            let orbital_inclination = Self::optional_numeric_to_string(row.orbital_inclination);
            let arg_of_periapsis = Self::optional_numeric_to_string(row.arg_of_periapsis);
            let mean_anomaly = Self::optional_numeric_to_string(row.mean_anomaly);
            let ascending_node = Self::optional_numeric_to_string(row.ascending_node);
            let distance_to_arrival = Self::optional_numeric_to_string(row.distance_to_arrival);
            let absolute_magnitude = Self::optional_numeric_to_string(row.absolute_magnitude);
            let solar_masses = Self::optional_numeric_to_string(row.solar_masses);
            let solar_radius = Self::optional_numeric_to_string(row.solar_radius);
            let surface_temperature = Self::optional_numeric_to_string(row.surface_temperature);
            let rotational_period = Self::optional_numeric_to_string(row.rotational_period);
            let axial_tilt = Self::optional_numeric_to_string(row.axial_tilt);
            let gravity = Self::optional_numeric_to_string(row.gravity);
            let earth_masses = Self::optional_numeric_to_string(row.earth_masses);
            let radius = Self::optional_numeric_to_string(row.radius);
            let surface_pressure = Self::optional_numeric_to_string(row.surface_pressure);
            let atmosphere_composition =
                Self::optional_json_to_string(row.atmosphere_composition.as_ref(), "body.atmosphere_composition", model)?;
            let solid_composition =
                Self::optional_json_to_string(row.solid_composition.as_ref(), "body.solid_composition", model)?;
            let materials = Self::optional_json_to_string(row.materials.as_ref(), "body.materials", model)?;
            let age = row.age.map(|value| value as i32);

            tx.execute(
                "insert into elite.body (system_id64, body_id, id64, name, update_time, type, sub_type, orbital_period, semi_major_axis, orbital_eccentricity, orbital_inclination, arg_of_periapsis, mean_anomaly, ascending_node, distance_to_arrival, main_star, age, spectral_class, luminosity, absolute_magnitude, solar_masses, solar_radius, surface_temperature, rotational_period, rotational_period_tidally_locked, axial_tilt, is_landable, gravity, earth_masses, radius, surface_pressure, volcanism_type, atmosphere_type, atmosphere_composition, solid_composition, terraforming_state, materials, reserve_level)
                 values ($1::elite.u64, $2::elite.u64, $3::elite.u64, $4, $5::timestamp, $6::elite.body_type_enum, $7::elite.body_sub_type_enum, $8::numeric, $9::numeric, $10::numeric, $11::numeric, $12::numeric, $13::numeric, $14::numeric, $15::numeric, $16, $17::integer, $18::elite.spectral_class_enum, $19::elite.luminosity_enum, $20::numeric, $21::numeric, $22::numeric, $23::numeric, $24::numeric, $25, $26::numeric, $27, $28::numeric, $29::numeric, $30::numeric, $31::numeric, $32::elite.volcanism_type_enum, $33::elite.atmosphere_type_enum, $34::jsonb, $35::jsonb, $36::elite.terraforming_state_enum, $37::jsonb, $38::elite.reserve_level_enum)",
                &[
                    &row.system_id64.to_string(),
                    &row.body_id.to_string(),
                    &row.id64.to_string(),
                    &row.name,
                    &row.update_time,
                    &body_type,
                    &sub_type,
                    &orbital_period,
                    &semi_major_axis,
                    &orbital_eccentricity,
                    &orbital_inclination,
                    &arg_of_periapsis,
                    &mean_anomaly,
                    &ascending_node,
                    &distance_to_arrival,
                    &row.main_star,
                    &age,
                    &spectral_class,
                    &luminosity,
                    &absolute_magnitude,
                    &solar_masses,
                    &solar_radius,
                    &surface_temperature,
                    &rotational_period,
                    &row.rotational_period_tidally_locked,
                    &axial_tilt,
                    &row.is_landable,
                    &gravity,
                    &earth_masses,
                    &radius,
                    &surface_pressure,
                    &volcanism_type,
                    &atmosphere_type,
                    &atmosphere_composition,
                    &solid_composition,
                    &terraforming_state,
                    &materials,
                    &reserve_level,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: format!("Failed to insert body '{}'", row.name),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.body_timestamps {
            tx.execute(
                "insert into elite.body_timestamp (system_id64, body_id, field_name, updated_at)
                 values ($1::elite.u64, $2::elite.u64, $3, $4::timestamp)",
                &[&row.system_id64.to_string(), &row.body_id.to_string(), &row.field_name, &row.updated_at],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert body_timestamp".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.body_parents {
            let parent_type = Self::enum_label(&row.parent_type, "body_parent.parent_type", model)?;

            tx.execute(
                "insert into elite.body_parent (system_id64, body_id, parent_order, parent_type, parent_body_id)
                 values ($1::elite.u64, $2::elite.u64, $3::smallint, $4::elite.body_parent_type_enum, $5::elite.u64)",
                &[
                    &row.system_id64.to_string(),
                    &row.body_id.to_string(),
                    &row.parent_order,
                    &parent_type,
                    &row.parent_body_id.to_string(),
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert body_parent".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.body_signals {
            let signal_counts =
                Self::optional_json_to_string(row.signal_counts.as_ref(), "body_signal.signal_counts", model)?;
            let genuses = match row.genuses.as_deref() {
                Some(values) => Some(Self::enum_array_labels(values, "body_signal.genuses", model)?),
                None => None,
            };

            tx.execute(
                "insert into elite.body_signal (system_id64, body_id, signal_counts, update_time, genuses)
                 values ($1::elite.u64, $2::elite.u64, $3::jsonb, $4::timestamp, $5::elite.codex_genus_enum[])",
                &[&row.system_id64.to_string(), &row.body_id.to_string(), &signal_counts, &row.update_time, &genuses],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert body_signal".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.body_belt_rings {
            let kind = Self::enum_label(&row.kind, "body_belt_ring.kind", model)?;
            let ring_type = Self::enum_label(&row.r#type, "body_belt_ring.type", model)?;
            let mass = row.mass.to_string();
            let inner_radius = row.inner_radius.to_string();
            let outer_radius = row.outer_radius.to_string();
            let id64 = row.id64.map(|value| value.to_string());

            tx.execute(
                "insert into elite.body_belt_ring (id, system_id64, body_id, kind, name, type, mass, inner_radius, outer_radius, id64)
                 values ($1, $2::elite.u64, $3::elite.u64, $4::elite.belt_ring_kind_enum, $5, $6::elite.ring_type_enum, $7::numeric, $8::numeric, $9::numeric, $10::elite.u64)",
                &[
                    &row.id,
                    &row.system_id64.to_string(),
                    &row.body_id.to_string(),
                    &kind,
                    &row.name,
                    &ring_type,
                    &mass,
                    &inner_radius,
                    &outer_radius,
                    &id64,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert body_belt_ring".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.body_belt_ring_signals {
            let signal_counts =
                Self::json_to_string(&row.signal_counts, "body_belt_ring_signal.signal_counts", model)?;
            tx.execute(
                "insert into elite.body_belt_ring_signal (belt_ring_id, signal_counts, update_time)
                 values ($1, $2::jsonb, $3::timestamp)",
                &[&row.belt_ring_id, &signal_counts, &row.update_time],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert body_belt_ring_signal".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.stations {
            let controlling_faction_state = Self::optional_enum_label(
                row.controlling_faction_state.as_ref(),
                "station.controlling_faction_state",
                model,
            )?;
            let primary_economy =
                Self::optional_enum_label(row.primary_economy.as_ref(), "station.primary_economy", model)?;
            let secondary_economy =
                Self::optional_enum_label(row.secondary_economy.as_ref(), "station.secondary_economy", model)?;
            let allegiance = Self::optional_enum_label(row.allegiance.as_ref(), "station.allegiance", model)?;
            let government = Self::optional_enum_label(row.government.as_ref(), "station.government", model)?;
            let station_type = Self::optional_enum_label(row.r#type.as_ref(), "station.type", model)?;
            let station_state = Self::optional_enum_label(row.state.as_ref(), "station.state", model)?;

            let distance_to_arrival = Self::optional_numeric_to_string(row.distance_to_arrival);
            let economies = Self::optional_json_to_string(row.economies.as_ref(), "station.economies", model)?;
            let services = match row.services.as_deref() {
                Some(values) => Some(Self::enum_array_labels(values, "station.services", model)?),
                None => None,
            };
            let latitude = Self::optional_numeric_to_string(row.latitude);
            let longitude = Self::optional_numeric_to_string(row.longitude);
            let landing_pad_large = row.landing_pad_large.map(|value| value as i32);
            let landing_pad_medium = row.landing_pad_medium.map(|value| value as i32);
            let landing_pad_small = row.landing_pad_small.map(|value| value as i32);
            let body_id = row.body_id.map(|value| value.to_string());

            tx.execute(
                "insert into elite.station (id, system_id64, body_id, name, market_id, update_time, real_name, carrier_name, controlling_faction, controlling_faction_state, distance_to_arrival, primary_economy, secondary_economy, economies, allegiance, government, services, type, state, latitude, longitude, landing_pad_large, landing_pad_medium, landing_pad_small, carrier_docking_access)
                 values ($1, $2::elite.u64, $3::elite.u64, $4, $5::bigint, $6::timestamp, $7, $8, $9, $10::elite.faction_state_enum, $11::numeric, $12::elite.economy_enum, $13::elite.economy_enum, $14::jsonb, $15::elite.allegiance_enum, $16::elite.government_enum, $17::elite.station_service_enum[], $18::elite.station_type_enum, $19::elite.station_state_enum, $20::numeric, $21::numeric, $22::integer, $23::integer, $24::integer, $25)",
                &[
                    &row.id,
                    &row.system_id64.to_string(),
                    &body_id,
                    &row.name,
                    &row.market_id,
                    &row.update_time,
                    &row.real_name,
                    &row.carrier_name,
                    &row.controlling_faction,
                    &controlling_faction_state,
                    &distance_to_arrival,
                    &primary_economy,
                    &secondary_economy,
                    &economies,
                    &allegiance,
                    &government,
                    &services,
                    &station_type,
                    &station_state,
                    &latitude,
                    &longitude,
                    &landing_pad_large,
                    &landing_pad_medium,
                    &landing_pad_small,
                    &row.carrier_docking_access,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: format!("Failed to insert station '{}'", row.name),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_markets {
            tx.execute(
                "insert into elite.station_market (station_id, prohibited_commodities, update_time)
                 values ($1, $2, $3::timestamp)",
                &[&row.station_id, &row.prohibited_commodities, &row.update_time],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_market".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_market_commodities {
            let category = Self::enum_label(&row.category, "station_market_commodity.category", model)?;
            let demand = row.demand as i32;
            let supply = row.supply as i32;
            let buy_price = row.buy_price as i32;
            let sell_price = row.sell_price as i32;

            tx.execute(
                "insert into elite.station_market_commodity (id, station_id, name, symbol, category, commodity_id, demand, supply, buy_price, sell_price)
                 values ($1, $2, $3, $4, $5::elite.commodity_category_enum, $6::integer, $7::integer, $8::integer, $9::integer, $10::integer)",
                &[
                    &row.id,
                    &row.station_id,
                    &row.name,
                    &row.symbol,
                    &category,
                    &row.commodity_id,
                    &demand,
                    &supply,
                    &buy_price,
                    &sell_price,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_market_commodity".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_shipyards {
            tx.execute(
                "insert into elite.station_shipyard (station_id, update_time)
                 values ($1, $2::timestamp)",
                &[&row.station_id, &row.update_time],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_shipyard".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_shipyard_ships {
            let ship_id = row.ship_id.to_string();
            tx.execute(
                "insert into elite.station_shipyard_ship (id, station_id, name, symbol, ship_id)
                 values ($1, $2, $3, $4, $5::numeric)",
                &[&row.id, &row.station_id, &row.name, &row.symbol, &ship_id],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_shipyard_ship".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_outfittings {
            tx.execute(
                "insert into elite.station_outfitting (station_id, update_time)
                 values ($1, $2::timestamp)",
                &[&row.station_id, &row.update_time],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_outfitting".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.station_outfitting_modules {
            let module_id = row.module_id.to_string();
            tx.execute(
                "insert into elite.station_outfitting_module (id, station_id, name, symbol, module_id, class, rating, category, ship)
                 values ($1, $2, $3, $4, $5::numeric, $6::integer, $7, $8, $9)",
                &[
                    &row.id,
                    &row.station_id,
                    &row.name,
                    &row.symbol,
                    &module_id,
                    &row.class,
                    &row.rating,
                    &row.category,
                    &row.ship,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert station_outfitting_module".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.system_powers {
            let power = Self::optional_enum_label(row.power.as_ref(), "system_power.power", model)?;

            tx.execute(
                "insert into elite.system_power (id, system_id64, power)
                 values ($1, $2::elite.u64, $3::elite.power_name_enum)",
                &[&row.id, &row.system_id64.to_string(), &power],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert system_power".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.power_conflict_progresses {
            let power =
                Self::optional_enum_label(row.power.as_ref(), "power_conflict_progress.power", model)?;
            let progress = row.progress.to_string();

            tx.execute(
                "insert into elite.power_conflict_progress (id, system_id64, power, progress)
                 values ($1, $2::elite.u64, $3::elite.power_name_enum, $4::numeric)",
                &[&row.id, &row.system_id64.to_string(), &power, &progress],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert power_conflict_progress".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        for row in rows.thargoid_wars {
            let current_state =
                Self::optional_enum_label(row.current_state.as_ref(), "thargoid_war.current_state", model)?;
            let success_state =
                Self::optional_enum_label(row.success_state.as_ref(), "thargoid_war.success_state", model)?;
            let failure_state =
                Self::optional_enum_label(row.failure_state.as_ref(), "thargoid_war.failure_state", model)?;
            let progress = Self::optional_numeric_to_string(row.progress);
            let days_remaining = Self::optional_numeric_to_string(row.days_remaining);
            let ports_remaining = Self::optional_numeric_to_string(row.ports_remaining);

            tx.execute(
                "insert into elite.thargoid_war (system_id64, current_state, success_state, failure_state, progress, days_remaining, ports_remaining, success_reached)
                 values ($1::elite.u64, $2::elite.thargoid_state_enum, $3::elite.thargoid_state_enum, $4::elite.thargoid_state_enum, $5::numeric, $6::numeric, $7::numeric, $8)",
                &[
                    &row.system_id64.to_string(),
                    &current_state,
                    &success_state,
                    &failure_state,
                    &progress,
                    &days_remaining,
                    &ports_remaining,
                    &row.success_reached,
                ],
            )
            .or_raise(|| DaoError {
                kind: DaoErrorKind::PostgresError,
                message: "Failed to insert thargoid_war".to_string(),
                failed_system: Some(model.clone()),
            })?;
        }

        Ok(())
    }

    /// Clones one enum value for use as a typed SQL parameter.
    fn enum_label<T: Clone>(value: &T, _field: &'static str, _model: &StarSystem) -> Result<T, DaoError> {
        Ok(value.clone())
    }

    /// Converts an optional enum value into its database label.
    fn optional_enum_label<T: Clone>(
        value: Option<&T>,
        _field: &'static str,
        _model: &StarSystem,
    ) -> Result<Option<T>, DaoError> {
        match value {
            Some(inner) => Ok(Some(inner.clone())),
            None => Ok(None),
        }
    }

    /// Converts an enum slice into database labels for enum array columns.
    fn enum_array_labels<T: Clone>(
        values: &[T],
        _field: &'static str,
        _model: &StarSystem,
    ) -> Result<Vec<T>, DaoError> {
        Ok(values.to_vec())
    }

    /// Converts a serializable value into a JSON string for `::jsonb` casts.
    fn json_to_string<T: Serialize>(
        value: &T,
        field: &'static str,
        model: &StarSystem,
    ) -> Result<String, DaoError> {
        serde_json::to_string(value).or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: format!("Failed to serialize JSON field {field}"),
            failed_system: Some(model.clone()),
        })
    }

    /// Converts an optional serializable value into an optional JSON string.
    fn optional_json_to_string<T: Serialize>(
        value: Option<&T>,
        field: &'static str,
        model: &StarSystem,
    ) -> Result<Option<String>, DaoError> {
        match value {
            Some(inner) => Ok(Some(Self::json_to_string(inner, field, model)?)),
            None => Ok(None),
        }
    }

    /// Converts optional `numeric` values to strings for explicit SQL casts.
    fn optional_numeric_to_string(value: Option<Numeric>) -> Option<String> {
        value.map(|number| number.to_string())
    }
}
