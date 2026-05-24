#![allow(dead_code)]

use std::env;
use std::path::{PathBuf};
use exn::{OptionExt, Result};
use exn::ResultExt;

#[derive(Debug)]
pub struct IngesterConfig {
    /// Directory containing the Spansh `items_<start>_to_<end>.json.gz` fragments.
    pub galaxy_dump_path: PathBuf,
    /// Path to the JSON checkpoint file used to resume ingestion across restarts.
    ///
    /// The checkpoint is intentionally located in the process working directory so
    /// each deployment of the binary keeps its own progress file next to it.
    pub checkpoint_path: PathBuf,
    pub db_host: String,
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
    /// Builds the runtime configuration.
    ///
    /// # Arguments
    ///
    /// * `dump_path_override` — when `Some`, replaces the default
    ///   `~/spansh_data/fragments` location for the directory that contains
    ///   the Spansh `items_<start>_to_<end>.json.gz` fragments. This lets
    ///   operators point the ingester at an alternate dump (e.g. a test
    ///   fixture directory) without recompiling. When `None`, the default
    ///   path is used.
    pub fn initialize(
        dump_path_override: Option<PathBuf>,
    ) -> Result<IngesterConfig, ConfigInitializationError> {
        let dump_path = match dump_path_override {
            Some(path) => path,
            None => {
                let mut default_path = env::home_dir().ok_or_raise(|| {
                    ConfigInitializationError(
                        "Could not determine home directory".to_string(),
                    )
                })?;
                default_path.push("spansh_data");
                default_path.push("fragments");
                default_path
            }
        };

        // The checkpoint file lives in the current working directory so operators
        // can keep distinct progress files per deployment without changing the
        // source tree.
        let mut checkpoint_path = env::current_dir().or_raise(|| {
            ConfigInitializationError(
                "Could not determine the current working directory for the checkpoint file"
                    .to_string(),
            )
        })?;
        checkpoint_path.push("ingest_checkpoint.json");

        Ok(IngesterConfig {
            galaxy_dump_path: dump_path,
            checkpoint_path,
            db_host: "localhost".to_string(),
            db_user: env::var("postgres_elite_user")
                .or_raise(|| ConfigInitializationError("Could not determine Postgres user".to_string()))?,
            db_password: env::var("postgres_elite_pwd")
                .or_raise(|| ConfigInitializationError("Could not determine Postgres password".to_string()))?,
        })
    }
}