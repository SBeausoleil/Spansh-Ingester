//! Integration tests for SystemDao covering all database operations.
//!
//! These tests verify that SystemDao correctly projects and inserts StarSystem data
//! into all relevant PostgreSQL tables in the `elite` schema.

use postgres::{Client, NoTls, Config};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use time::{PrimitiveDateTime, UtcDateTime};

// Import the project's modules through the crate
use spansh_ingester::dao::system_dao::SystemDao;
use spansh_ingester::ingester_conf::IngesterConfig;
use spansh_ingester::model::system::{StarSystem, Coordinates, PowerConflictProgressEntry, ThargoidWar};
use spansh_ingester::model::body::Body;
use spansh_ingester::model::faction::Faction;
use spansh_ingester::model::station::Station;
use spansh_ingester::model::enums::*;

// ============================================================================
// Helper Functions for Test Setup and Teardown
// ============================================================================

/// Loads the IngesterConfig from environment variables.
/// Requires `postgres_elite_user` and `postgres_elite_pwd` env vars.
fn get_test_config() -> IngesterConfig {
    IngesterConfig {
        galaxy_dump_path: Default::default(),
        checkpoint_path: Default::default(),
        db_host: "localhost".to_string(),
        db_user: std::env::var("postgres_elite_user")
            .expect("postgres_elite_user env var required"),
        db_password: std::env::var("postgres_elite_pwd")
            .expect("postgres_elite_pwd env var required"),
    }
}

/// Creates a direct database connection for test cleanup.
fn get_test_db_client() -> Result<Client, Box<dyn std::error::Error>> {
    let config = get_test_config();
    let mut pg_conf = Config::new();
    pg_conf
        .user(&config.db_user)
        .password(&config.db_password)
        .host(&config.db_host);

    Ok(pg_conf.connect(NoTls)?)
}

/// Cleans up all test data by deleting a specific system from the database.
/// ON DELETE CASCADE handles cascading deletes from the schema.
fn cleanup_test_system(system_id: i64) {
    if let Ok(mut client) = get_test_db_client() {
        let _ = client.execute("DELETE FROM elite.system WHERE id64 = $1", &[&system_id]);
    }
}

/// Creates a minimal valid UTC timestamp.
fn test_timestamp() -> UtcDateTime {
    let fmt = time::macros::format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    let pdt = PrimitiveDateTime::parse("2026-05-23 10:00:00", fmt)
        .expect("static test timestamp should parse");
    UtcDateTime::new(pdt.date(), pdt.time())
}

/// Creates a minimal valid StarSystem with only required fields.
fn create_minimal_system(id64: u64, name: &str) -> StarSystem {
    let mut system = StarSystem {
        id64,
        name: name.to_string(),
        coords: Coordinates {
            x: 100.0,
            y: 200.0,
            z: 300.0,
        },
        allegiance: Some(Allegiance::Alliance),
        government: Some(Government::Democracy),
        primary_economy: Some(Economy::Industrial),
        secondary_economy: Some(Economy::Service),
        security: Some(Security::High),
        population: 5_000_000,
        body_count: 1,
        date: test_timestamp(),
        bodies: vec![],
        stations: vec![],
        controlling_faction: None,
        factions: vec![],
        power_state: None,
        power_conflict_progress: vec![],
        powers: vec![],
        timestamps: None,
        controlling_power: None,
        power_state_control_progress: None,
        power_state_reinforcement: None,
        power_state_undermining: None,
        thargoid_war: None,
    };

    // Ensure all factions (including those from stations and controlling faction) are present
    system.ensure_all_factions_present();

    system
}

/// Creates a minimal valid Body.
fn create_minimal_body() -> Body {
    Body {
        id64: 100_000_001,
        body_id: 1,
        name: "Test Body".to_string(),
        update_time: test_timestamp(),
        r#type: Some(BodyType::Planet),
        sub_type: Some(BodySubType::RockyBody),
        orbital_period: None,
        semi_major_axis: None,
        orbital_eccentricity: None,
        orbital_inclination: None,
        arg_of_periapsis: None,
        mean_anomaly: None,
        ascending_node: None,
        distance_to_arrival: None,
        main_star: None,
        age: 0,
        spectral_class: None,
        luminosity: None,
        absolute_magnitude: None,
        solar_masses: None,
        solar_radius: None,
        surface_temperature: None,
        rotational_period: None,
        rotational_period_tidally_locked: None,
        axial_tilt: None,
        parents: vec![],
        is_landable: None,
        gravity: None,
        earth_masses: None,
        radius: None,
        surface_pressure: None,
        volcanism_type: None,
        atmosphere_type: None,
        atmosphere_composition: None,
        solid_composition: None,
        terraforming_state: None,
        materials: None,
        signals: None,
        reserve_level: None,
        rings: vec![],
        belts: vec![],
        timestamps: None,
        stations: vec![],
    }
}

/// Creates a minimal valid Faction.
fn create_minimal_faction(name: &str) -> Faction {
    Faction {
        name: name.to_string(),
        state: Some(FactionState::None),
        allegiance: Some(Allegiance::Alliance),
        government: Some(Government::Democracy),
        influence: Some(Decimal::from_str_exact("0.5").unwrap()),
        active_states: vec![],
        pending_states: vec![],
        recovering_states: vec![],
    }
}

/// Creates a minimal valid Station with realistic market ID.
fn create_minimal_station() -> Station {
    Station {
        name: "Test Station".to_string(),
        market_id: 3_704_919_296,
        update_time: test_timestamp(),
        real_name: None,
        carrier_name: None,
        controlling_faction: "Test Faction".to_string(),
        controlling_faction_state: FactionState::None,
        distance_to_arrival: Some(Decimal::from_str_exact("500.0").unwrap()),
        primary_economy: Some(Economy::Industrial),
        secondary_economy: None,
        economies: None,
        allegiance: Some(Allegiance::Alliance),
        government: Some(Government::Democracy),
        services: vec![],
        r#type: StationType::OrbisStarport,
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

// ============================================================================
// Tests for System and Faction Operations
// ============================================================================

/// Test that SystemDao::insert successfully inserts a minimal system row.
#[test]
fn test_insert_system_basic() {
    let system_id = 1_000_001u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let system = create_minimal_system(system_id, "Test System 1");

    let result = dao.insert(&system);
    assert!(result.is_ok(), "SystemDao insert should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert updates an existing system.
#[test]
fn test_insert_system_upsert() {
    let system_id = 1_000_002u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 2 Original");

    // First insert
    assert!(dao.insert(&system).is_ok(), "First insert should succeed");

    // Update the system name and reinsert
    system.name = "Test System 2 Updated".to_string();
    system.population = 10_000_000;

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Second insert (upsert) should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds system factions.
#[test]
fn test_insert_system_with_factions() {
    let system_id = 1_000_003u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 3");
    system.factions = vec![
        create_minimal_faction("Test Faction 1"),
        create_minimal_faction("Test Faction 2"),
    ];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with factions should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds controlling faction.
#[test]
fn test_insert_system_with_controlling_faction() {
    let system_id = 1_000_004u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 4");
    system.controlling_faction = Some(create_minimal_faction("Controlling Faction"));

    // Ensure controlling faction is added to factions list
    system.ensure_all_factions_present();

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with controlling faction should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

// ============================================================================
// Tests for Power and War Operations
// ============================================================================

/// Test that SystemDao::insert adds system powers.
#[test]
fn test_insert_system_with_powers() {
    let system_id = 1_000_010u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 10");
    system.powers = vec![Some(PowerName::AislingDuval), Some(PowerName::ArchonDelaine)];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with powers should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds power conflict progress.
#[test]
fn test_insert_system_with_power_conflict_progress() {
    let system_id = 1_000_011u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 11");
    system.power_conflict_progress = vec![
        PowerConflictProgressEntry {
            power: Some(PowerName::AislingDuval),
            progress: Decimal::from_str_exact("0.35").unwrap(),
        },
    ];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with power conflict progress should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds thargoid war data.
#[test]
fn test_insert_system_with_thargoid_war() {
    let system_id = 1_000_012u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 12");
    system.thargoid_war = Some(ThargoidWar {
        current_state: Some(ThargoidState::ThargoidControlled),
        success_state: Some(ThargoidState::ThargoidRecovery),
        failure_state: Some(ThargoidState::ThargoidHarvest),
        progress: Some(Decimal::from_str_exact("0.45").unwrap()),
        days_remaining: Decimal::from_str_exact("10.5").unwrap(),
        ports_remaining: Decimal::from_str_exact("3").unwrap(),
        success_reached: Some(false),
    });

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with thargoid war should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

// ============================================================================
// Tests for Body Operations
// ============================================================================

/// Test that SystemDao::insert adds bodies.
#[test]
fn test_insert_system_with_bodies() {
    let system_id = 1_000_020u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 20");
    system.bodies = vec![create_minimal_body()];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with bodies should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds body with timestamps.
#[test]
fn test_insert_system_with_body_timestamps() {
    let system_id = 1_000_021u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 21");
    let mut body = create_minimal_body();
    let mut map = BTreeMap::new();
    map.insert("meanAnomaly".to_string(), test_timestamp());
    body.timestamps = Some(map);
    system.bodies = vec![body];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with body timestamps should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert adds body with rings.
#[test]
fn test_insert_system_with_body_rings() {
    let system_id = 1_000_022u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 22");
    let mut body = create_minimal_body();
    body.rings = vec![
        spansh_ingester::model::body::RingOrBelt {
            name: "Ring A".to_string(),
            r#type: RingType::Rocky,
            mass: Decimal::from_str_exact("1000000.0").unwrap(),
            inner_radius: Decimal::from_str_exact("100000.0").unwrap(),
            outer_radius: Decimal::from_str_exact("150000.0").unwrap(),
            id64: Some(200_000_001),
            signals: None,
        },
    ];
    system.bodies = vec![body];

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with body rings should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

// ============================================================================
// Tests for Station Operations
// ============================================================================

/// Test that SystemDao::insert adds stations.
#[test]
fn test_insert_system_with_stations() {
    let system_id = 1_000_030u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 30");
    let mut body = create_minimal_body();
    body.stations = vec![create_minimal_station()];
    system.bodies = vec![body];

    // Ensure all factions (including station controlling factions) are present
    system.ensure_all_factions_present();

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Insert with stations should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

/// Test that SystemDao::insert handles system with multiple bodies and complex data.
#[test]
fn test_insert_system_complex_scenario() {
    let system_id = 1_000_040u64;
    let config = get_test_config();
    let mut dao = SystemDao::new(&config).expect("SystemDao creation failed");

    let mut system = create_minimal_system(system_id, "Test System 40 Complex");

    // Add multiple bodies
    system.bodies = (1..=2)
        .map(|i| {
            let mut body = create_minimal_body();
            body.body_id = i as u64;
            body.id64 = 100_000_000 + i as u64;
            body.name = format!("Body {}", i);
            body
        })
        .collect();

    // Add factions
    system.factions = vec![
        create_minimal_faction("Faction A"),
        create_minimal_faction("Faction B"),
    ];

    // Add controlling faction
    system.controlling_faction = Some(create_minimal_faction("Control Faction"));

    // Add powers
    system.powers = vec![Some(PowerName::AislingDuval)];

    // Add power state info
    system.power_state = Some(PowerState::Stronghold);
    system.controlling_power = Some(PowerName::AislingDuval);
    system.power_state_control_progress = Some(Decimal::from_str_exact("0.6").unwrap());

    // Ensure all factions are present
    system.ensure_all_factions_present();

    let result = dao.insert(&system);
    assert!(result.is_ok(), "Complex system insert should succeed: {:?}", result);

    cleanup_test_system(system_id as i64);
}

// ============================================================================
// Metadata Tests
// ============================================================================

/// Test that SystemDao::new successfully creates a DAO with valid config.
#[test]
fn test_system_dao_creation() {
    let config = get_test_config();
    let result = SystemDao::new(&config);

    assert!(result.is_ok(), "SystemDao creation should succeed with valid config");
}

/// Test that SystemDao fails gracefully with invalid credentials.
#[test]
fn test_system_dao_creation_invalid_credentials() {
    let config = IngesterConfig {
        galaxy_dump_path: Default::default(),
        checkpoint_path: Default::default(),
        db_host: "localhost".to_string(),
        db_user: "invalid_user".to_string(),
        db_password: "invalid_password".to_string(),
    };

    let result = SystemDao::new(&config);

    // This test expects a connection error; the test passes if we get an error
    assert!(
        result.is_err(),
        "SystemDao creation should fail with invalid credentials"
    );
}

