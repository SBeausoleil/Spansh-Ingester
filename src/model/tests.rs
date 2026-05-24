use std::path::PathBuf;

use super::system::GalaxyDump;

/// Returns the absolute path to the repository sample JSON file.
fn sample_json_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sample.json")
}

/// Loads the repository sample JSON into memory as a UTF-8 string.
fn read_sample_json() -> Result<String, std::io::Error> {
    std::fs::read_to_string(sample_json_path())
}

/// Validates that the full sample dump deserializes into the application data model.
#[test]
fn parses_sample_json_into_galaxy_dump() {
    let json = read_sample_json().expect("sample.json should be readable from the crate root");

    let parsed: GalaxyDump = serde_json::from_str(&json)
        .expect("sample.json must deserialize into model::system::GalaxyDump");

    assert!(!parsed.is_empty(), "sample.json should contain at least one system");
}

/// Validates key fields in the first system to ensure nested structures are parsed correctly.
#[test]
fn parses_expected_fields_for_first_sample_system() {
    let json = read_sample_json().expect("sample.json should be readable from the crate root");
    let parsed: GalaxyDump = serde_json::from_str(&json)
        .expect("sample.json must deserialize into model::system::GalaxyDump");

    let first_system = parsed
        .first()
        .expect("sample.json should contain at least one system entry");

    assert_eq!(first_system.id64, 688319);
    assert_eq!(first_system.name, "Cygni X-3");
    assert_eq!(first_system.body_count, 17);
    assert!(
        first_system.bodies.len() >= 17,
        "serialized bodies should contain at least the declared bodyCount"
    );
}

/// Validates that station vectors use lenient deserialization and drop invalid entries.
#[test]
fn drops_invalid_stations_during_system_deserialization() {
    let json = r#"
[
  {
    "id64": 42,
    "name": "Test",
    "coords": { "x": 0.0, "y": 0.0, "z": 0.0 },
    "date": "2026-01-01 00:00:00+00",
    "bodies": [
      {
        "id64": 100,
        "bodyId": 1,
        "name": "Test A 1",
        "updateTime": "2026-01-01 00:00:00+00",
        "stations": [
          {
            "name": "Body Valid",
            "id": 10,
            "updateTime": "2026-01-01 00:00:00+00",
            "controllingFaction": "Body Faction",
            "type": "Outpost"
          },
          {
            "name": "",
            "id": 11,
            "updateTime": "2026-01-01 00:00:00+00",
            "controllingFaction": "Body Faction",
            "type": "Outpost"
          }
        ]
      }
    ],
    "stations": [
      {
        "name": "Valid Station",
        "id": 1,
        "updateTime": "2026-01-01 00:00:00+00",
        "controllingFaction": "Pilots Federation",
        "type": "Outpost"
      },
      {
        "name": "Missing Faction",
        "id": 2,
        "updateTime": "2026-01-01 00:00:00+00",
        "type": "Outpost"
      },
      {
        "name": "Settlement Should Drop",
        "id": 3,
        "updateTime": "2026-01-01 00:00:00+00",
        "controllingFaction": "Faction",
        "type": "Settlement"
      }
    ]
  }
]
"#;

    let parsed: GalaxyDump =
        serde_json::from_str(json).expect("fixture should deserialize into GalaxyDump");
    let system = parsed.first().expect("fixture should contain one system");

    let system_stations = system
        .stations
        .as_ref()
        .expect("system stations should be present");
    assert_eq!(
        system_stations.len(),
        1,
        "invalid system-level stations should be filtered out"
    );
    assert_eq!(
        system_stations[0].controlling_faction,
        "Pilots Federation",
        "retained stations should carry a required controlling faction"
    );

    let body_stations = system.bodies[0]
        .stations
        .as_ref()
        .expect("body stations should be present");
    assert_eq!(
        body_stations.len(),
        1,
        "invalid body-level stations should be filtered out"
    );
    assert_eq!(body_stations[0].controlling_faction, "Body Faction");
}


