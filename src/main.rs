mod filter;

use exn::{Result, ResultExt};
use log::{error, info, log};
use simple_logger::SimpleLogger;
use spansh_ingester::dao::system_dao::SystemDao;
use spansh_ingester::ingester_conf::IngesterConfig;
use spansh_ingester::parser;

fn main() {
    // Configure logging
    SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .with_local_timestamps()
        .init()
        .unwrap();

    // Run
    if let Err(e) = run() {
        error!("Fatal: {e:#?}");
        std::process::exit(1);
    }
}

#[derive(Debug)]
struct IngesterError(String);
impl std::fmt::Display for IngesterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ingester error: {}", self.0)
    }
}
impl std::error::Error for IngesterError {}

fn run() -> Result<(), IngesterError> {
    info!("Starting ingestion");
    let config = IngesterConfig::initialize()
        .or_raise(|| IngesterError("Failed to initialize the configuration".to_string()))?;
    let mut reader =
        parser::GalaxyDumpStreamReader::new(&config.galaxy_dump_path).or_raise(|| {
            IngesterError(format!(
                "Failed to create reader for path: {:?}",
                config.galaxy_dump_path
            ))
        })?;

    let mut dao =
        SystemDao::new(&config).or_raise(|| IngesterError("Failed to create DAO".to_string()))?;

    let mut read_counter: u64 = 0;
    let mut write_counter: u64 = 0;
    loop {
        match reader
            .next_system()
            .or_raise(|| IngesterError(format!("Failed to read next system at index {read_counter}")))?
        {
            Some(mut system) => {
                read_counter += 1;
                if !filter::accept(&system) {
                    continue;
                }
                filter::remove_uninteresting_data(&mut system);
                dao.insert(&system)
                    .or_raise(|| IngesterError("Failed to insert system".to_string()))?;
                write_counter += 1;

                if write_counter % 100 == 0 {
                    info!(
                        "Ingested {} systems, {} written to database",
                        read_counter, write_counter
                    );
                }
            }
            None => {
                info!("Nothing more to read, exiting...");
                return Ok(());
            }
        }
    }
}
