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
    assert_eq!(first_system.body_count, Some(17));
    assert!(
        first_system.bodies.len() >= 17,
        "serialized bodies should contain at least the declared bodyCount"
    );
}


