#![allow(dead_code)]

use std::env;
use std::path::{PathBuf};
use exn::{OptionExt, Result};
use exn::ResultExt;

#[derive(Debug)]
pub struct IngesterConfig {
    pub galaxy_dump_path: PathBuf,
    pub db_url: String,
    pub db_user: String,
    pub db_password: String
}

#[derive(Debug)]
pub struct ConfigInitializationError(String);

impl core::fmt::Display for ConfigInitializationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Initialization error: {}", self.0)
    }
}

impl core::error::Error for ConfigInitializationError {}

impl IngesterConfig {
    pub fn initialize() -> Result<IngesterConfig, ConfigInitializationError> {
        let mut dump_path = env::home_dir()
            .ok_or_raise(|| ConfigInitializationError("Could not determine home directory".to_string()))?;
        dump_path.push("spansh_data");
        dump_path.push("galaxy.json.gz");
        Ok(IngesterConfig {
            galaxy_dump_path: dump_path,
            db_url: "localhost:5432/postgres".to_string(),
            db_user: env::var("postgres_elite_user")
                .or_raise(|| ConfigInitializationError("Could not determine Postgres user".to_string()))?,
            db_password: env::var("postgres_elite_pwd")
                .or_raise(|| ConfigInitializationError("Could not determine Postgres password".to_string()))?,
        })
    }
}