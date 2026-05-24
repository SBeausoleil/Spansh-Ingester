mod filter;

use spansh_ingester::ingester_conf::IngesterConfig;
use exn::{Result, ResultExt};
use spansh_ingester::dao::system_dao::SystemDao;
use spansh_ingester::parser;

fn main() {
    if let Err(e) = run() {
        eprintln!("Fatal: {e:?}");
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
    println!("Start");
    let config = IngesterConfig::initialize()
        .or_raise(|| IngesterError("Failed to initialize the configuration".to_string()))?;
    let mut reader =
        parser::GalaxyDumpStreamReader::new(&config.galaxy_dump_path).or_raise(|| {
            IngesterError(format!(
                "Failed to create reader for path: {:?}",
                config.galaxy_dump_path
            ))
        })?;

    let mut dao = SystemDao::new(&config)
        .or_raise(|| IngesterError("Failed to create DAO".to_string()))?;

    let mut counter = 0;
    loop {
        match reader.next_system() {
            Ok(Some(system)) => {
                println!("System: {:?}\n", system);
                dao.insert(&system).or_raise(|| IngesterError("Failed to insert system".to_string()))?;
                counter += 1;
                if counter == 5 {
                    return Ok(());
                }
            }
            Ok(None) => {
                println!("Nothing to read");
                return Ok(());
            }
            Err(e) => {
                println!("Error: {:?}", e);
            }
        }
    }
}
