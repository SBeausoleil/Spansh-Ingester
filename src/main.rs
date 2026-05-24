mod filter;

use exn::{ErrorExt, Result, ResultExt};
use log::{error, info};
use simple_logger::SimpleLogger;
use spansh_ingester::checkpoint::{self, Checkpoint};
use spansh_ingester::dao::system_dao::SystemDao;
use spansh_ingester::ingester_conf::IngesterConfig;
use spansh_ingester::parser;

use std::path::PathBuf;
use std::rc::Rc;

/// Parses the optional dump-path override from `std::env::args`.
///
/// Supported forms (first match wins):
/// * `--dump-path <PATH>` / `--dump-path=<PATH>`
/// * `-d <PATH>` / `-d=<PATH>`
/// * a single bare positional argument (interpreted as the dump path)
///
/// `--help` / `-h` print a short usage message to stdout and signal the
/// caller to exit cleanly via `Ok(None)` + a sentinel handled in `main`.
/// Returns `Ok(None)` when no override was provided and `Err(_)` when the
/// arguments cannot be interpreted.
fn parse_dump_path_override_from_args() -> Result<Option<PathBuf>, IngesterError> {
    let mut args = std::env::args();
    // Skip the binary name; on some platforms this can be missing, so a
    // default of "spansh_ingester" is used to keep error messages stable.
    let _bin = args.next().unwrap_or_else(|| "spansh_ingester".to_string());

    let mut positional: Option<PathBuf> = None;
    let mut flagged: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage();
                // Sentinel: empty path means "help was requested, exit cleanly".
                return Err(IngesterError("__help_requested__".to_string()).raise());
            }
            "--dump-path" | "-d" => {
                let value = args.next().ok_or_else(|| {
                    IngesterError(format!("Missing value for {arg} argument")).raise()
                })?;
                if flagged.is_some() {
                    return Err(IngesterError(
                        "--dump-path/-d specified more than once".to_string(),
                    )
                    .raise());
                }
                flagged = Some(PathBuf::from(value));
            }
            other if other.starts_with("--dump-path=") => {
                let value = &other["--dump-path=".len()..];
                if flagged.is_some() {
                    return Err(IngesterError(
                        "--dump-path specified more than once".to_string(),
                    )
                    .raise());
                }
                flagged = Some(PathBuf::from(value));
            }
            other if other.starts_with("-d=") => {
                let value = &other["-d=".len()..];
                if flagged.is_some() {
                    return Err(
                        IngesterError("-d specified more than once".to_string()).raise(),
                    );
                }
                flagged = Some(PathBuf::from(value));
            }
            other if other.starts_with('-') => {
                return Err(IngesterError(format!("Unknown argument: {other}")).raise());
            }
            other => {
                if positional.is_some() {
                    return Err(IngesterError(format!(
                        "Unexpected extra positional argument: {other}"
                    ))
                    .raise());
                }
                positional = Some(PathBuf::from(other));
            }
        }
    }

    // Flagged form wins over the positional shorthand so explicit intent is
    // never silently overridden by a stray trailing argument.
    Ok(flagged.or(positional))
}

/// Prints CLI usage to stdout.
fn print_usage() {
    println!(
        "Usage: spansh_ingester [OPTIONS] [DUMP_PATH]\n\
         \n\
         Arguments:\n  \
           [DUMP_PATH]            Optional path to the directory containing\n  \
                                  items_<start>_to_<end>.json.gz fragments.\n\
         \n\
         Options:\n  \
           -d, --dump-path <PATH> Same as the positional DUMP_PATH argument.\n  \
           -h, --help             Print this help message and exit."
    );
}

fn main() {
    // Configure logging
    SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .with_local_timestamps()
        .init()
        .unwrap();

    // Run
    if let Err(e) = run() {
        // `--help` is reported through the error channel using a sentinel so
        // CLI parsing can stay inside `run`'s `Result`-based flow.
        if e.0 == "__help_requested__" {
            return;
        }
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

    // Parse CLI overrides before touching anything else so `--help` and bad
    // arguments fail fast without performing any I/O.
    let dump_path_override = parse_dump_path_override_from_args()?;
    if let Some(path) = &dump_path_override {
        info!("Overriding default galaxy dump path with {:?}", path);
    }

    let config = IngesterConfig::initialize(dump_path_override)
        .or_raise(|| IngesterError("Failed to initialize the configuration".to_string()))?;

    // Load any previously persisted checkpoint so ingestion resumes near the
    // last fragment that was being processed. Missing checkpoint = first run.
    let existing_checkpoint = checkpoint::load(&config.checkpoint_path).or_raise(|| {
        IngesterError(format!(
            "Failed to load checkpoint at {:?}",
            config.checkpoint_path
        ))
    })?;
    if let Some(cp) = &existing_checkpoint {
        if cp.completed {
            info!(
                "Checkpoint at {:?} reports completion; nothing to do.",
                config.checkpoint_path
            );
            return Ok(());
        }
        if let Some(name) = &cp.next_fragment {
            info!("Resuming ingestion from fragment {name:?}");
        }
    }
    let resume_from: Option<String> = existing_checkpoint
        .as_ref()
        .and_then(|cp| cp.next_fragment.clone());

    // The callback below mutates the checkpoint file every time the reader
    // opens a new fragment. We wrap the path in `Rc<RefCell<_>>` so both the
    // closure and post-loop completion logic can share it without unsafe.
    let checkpoint_path = Rc::new(config.checkpoint_path.clone());
    let checkpoint_path_for_cb = Rc::clone(&checkpoint_path);
    let on_fragment_open = Box::new(move |path: &std::path::Path| {
        let fragment_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        info!("Opened fragment {fragment_name}");
        let cp = Checkpoint {
            next_fragment: Some(fragment_name.clone()),
            completed: false,
        };
        if let Err(e) = checkpoint::save_atomic(&checkpoint_path_for_cb, &cp) {
            // Checkpoint persistence failures are logged but must not abort
            // ingestion: the program can keep ingesting; worst-case the next
            // restart redoes more work than strictly necessary.
            error!(
                "Failed to persist checkpoint for fragment {fragment_name}: {e:#?}"
            );
        }
    });

    let mut reader = parser::FragmentedGalaxyReader::new(
        &config.galaxy_dump_path,
        resume_from.as_deref(),
        on_fragment_open,
    )
    .or_raise(|| {
        IngesterError(format!(
            "Failed to create fragmented reader for path: {:?}",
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
                // Mark the checkpoint as completed so subsequent launches
                // become no-ops until the operator clears it.
                let completion = Checkpoint {
                    next_fragment: None,
                    completed: true,
                };
                if let Err(e) = checkpoint::save_atomic(&checkpoint_path, &completion) {
                    error!(
                        "Failed to persist completion checkpoint at {:?}: {e:#?}",
                        checkpoint_path
                    );
                }
                return Ok(());
            }
        }
    }
}
