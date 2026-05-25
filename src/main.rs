mod filter;

use core::error::Error;
use exn::{ErrorExt, Result, ResultExt};
use log::{error, info};
use simple_logger::SimpleLogger;
use spansh_ingester::checkpoint::{self, Checkpoint};
use spansh_ingester::dao::system_dao::SystemDao;
use spansh_ingester::fragmenter;
use spansh_ingester::ingester_conf::IngesterConfig;
use spansh_ingester::parser;

use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;

/// Sentinel payload used to exit cleanly after printing usage text.
const HELP_REQUESTED_SENTINEL: &str = "__help_requested__";

/// The supported top-level execution modes.
#[derive(Debug)]
enum ProgramMode {
    /// Run the existing database ingestion pipeline.
    Ingest {
        /// Optional override for the fragment directory to ingest from.
        dump_path_override: Option<PathBuf>,
    },
    /// Split one gzip-compressed JSON array into fragment files.
    Fragment {
        /// Path to the source `.json.gz` file to split.
        source_path: PathBuf,
        /// Maximum number of top-level array elements per fragment.
        items_per_fragment: usize,
    },
}

/// Parses all CLI arguments and returns the selected execution mode.
fn parse_program_mode_from_args() -> Result<ProgramMode, IngesterError> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("--help") | Some("-h") | Some("help") => {
            print_usage();
            Err(help_requested_error())
        }
        Some("fragment") => parse_fragment_mode_from_args(&args[1..]),
        Some("ingest") => parse_ingest_mode_from_args(&args[1..]),
        _ => parse_ingest_mode_from_args(&args),
    }
}

/// Parses the argument tail shared by ingest and fragment modes.
///
/// Supported forms are:
/// * `--dump-path <PATH>` / `--dump-path=<PATH>`
/// * `-d <PATH>` / `-d=<PATH>`
/// * one or more bare positional arguments
fn parse_dump_path_and_positionals(
    arguments: &[String],
) -> Result<(Option<PathBuf>, Vec<String>), IngesterError> {
    let mut positional: Vec<String> = Vec::new();
    let mut flagged: Option<PathBuf> = None;
    let mut index: usize = 0;

    while index < arguments.len() {
        let arg = &arguments[index];
        match arg.as_str() {
            "--dump-path" | "-d" => {
                let value = arguments.get(index + 1).ok_or_else(|| {
                    IngesterError(format!("Missing value for {arg} argument")).raise()
                })?;
                if flagged.is_some() {
                    return Err(IngesterError(
                        "--dump-path/-d specified more than once".to_string(),
                    )
                    .raise());
                }
                flagged = Some(PathBuf::from(value));
                index += 2;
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
                index += 1;
            }
            other if other.starts_with("-d=") => {
                let value = &other["-d=".len()..];
                if flagged.is_some() {
                    return Err(IngesterError("-d specified more than once".to_string()).raise());
                }
                flagged = Some(PathBuf::from(value));
                index += 1;
            }
            "--help" | "-h" => {
                return Err(IngesterError(
                    "Help flags must appear before the selected execution mode arguments".to_string(),
                )
                .raise());
            }
            other if other.starts_with('-') => {
                return Err(IngesterError(format!("Unknown argument: {other}")).raise());
            }
            other => {
                positional.push(other.to_string());
                index += 1;
            }
        }
    }

    Ok((flagged, positional))
}

/// Parses arguments for the ingestion mode.
fn parse_ingest_mode_from_args(arguments: &[String]) -> Result<ProgramMode, IngesterError> {
    if arguments.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_usage();
        return Err(help_requested_error());
    }

    let (flagged, positional) = parse_dump_path_and_positionals(arguments)?;
    if positional.len() > 1 {
        return Err(IngesterError(format!(
            "Unexpected extra positional argument: {}",
            positional[1]
        ))
        .raise());
    }

    Ok(ProgramMode::Ingest {
        dump_path_override: flagged.or_else(|| positional.first().map(PathBuf::from)),
    })
}

/// Parses arguments for the fragmentation mode.
fn parse_fragment_mode_from_args(arguments: &[String]) -> Result<ProgramMode, IngesterError> {
    if arguments.iter().any(|arg| arg == "--help" || arg == "-h") {
        print_fragment_usage();
        return Err(help_requested_error());
    }

    let (flagged, positional) = parse_dump_path_and_positionals(arguments)?;
    let (source_path, items_per_fragment_arg) = match flagged {
        Some(path) => {
            if positional.len() != 1 {
                return Err(IngesterError(
                    "Fragmentation mode requires exactly one ITEMS_PER_FRAGMENT positional argument when --dump-path/-d is used".to_string(),
                )
                .raise());
            }
            (path, positional[0].as_str())
        }
        None => {
            if positional.len() != 2 {
                return Err(IngesterError(
                    "Fragmentation mode requires DUMP_PATH and ITEMS_PER_FRAGMENT positional arguments".to_string(),
                )
                .raise());
            }
            (PathBuf::from(&positional[0]), positional[1].as_str())
        }
    };

    let items_per_fragment = parse_items_per_fragment(items_per_fragment_arg)?;
    Ok(ProgramMode::Fragment {
        source_path,
        items_per_fragment,
    })
}

/// Parses the fragment size argument and validates that it is strictly positive.
fn parse_items_per_fragment(raw_value: &str) -> Result<usize, IngesterError> {
    let value = raw_value.parse::<usize>().map_err(|_| {
        IngesterError(format!(
            "ITEMS_PER_FRAGMENT must be a positive integer, got {raw_value:?}"
        ))
        .raise()
    })?;

    if value == 0 {
        return Err(IngesterError(
            "ITEMS_PER_FRAGMENT must be greater than 0".to_string(),
        )
        .raise());
    }

    Ok(value)
}

/// Builds the sentinel error used after printing usage text.
fn help_requested_error() -> exn::Exn<IngesterError> {
    IngesterError(HELP_REQUESTED_SENTINEL.to_string()).raise()
}

/// Prints CLI usage to stdout.
fn print_usage() {
    println!(
        "Usage:\n\
         \
           spansh_ingester [OPTIONS] [DUMP_PATH]\n\
           spansh_ingester ingest [OPTIONS] [DUMP_PATH]\n\
           spansh_ingester fragment [OPTIONS] <DUMP_PATH> <ITEMS_PER_FRAGMENT>\n\
         \n\
         Ingestion mode:\n  \
           [DUMP_PATH]            Optional path to the directory containing\n  \
                                  items_<start>_to_<end>.json.gz fragments.\n\
         \n\
         Fragmentation mode:\n  \
           <DUMP_PATH>            Path to the source .json.gz file that contains\n  \
                                  a top-level JSON array to split.\n  \
           <ITEMS_PER_FRAGMENT>   Maximum number of array elements per output\n  \
                                  fragment file.\n\
         \n\
         Options:\n  \
           -d, --dump-path <PATH> Supplies DUMP_PATH as an option instead of a\n  \
                                  positional argument. In fragment mode this\n  \
                                  leaves only ITEMS_PER_FRAGMENT positional.\n  \
           -h, --help             Print this help message and exit."
    );
}

/// Prints the dedicated fragmentation-mode usage summary to stdout.
fn print_fragment_usage() {
    println!(
        "Usage:\n\
         \
           spansh_ingester fragment [OPTIONS] <DUMP_PATH> <ITEMS_PER_FRAGMENT>\n\
         \n\
         Examples:\n  \
           spansh_ingester fragment C:/data/galaxy.json.gz 5000\n  \
           spansh_ingester fragment --dump-path ~/spansh_data/galaxy.json.gz 5000\n\
         \n\
         Options:\n  \
           -d, --dump-path <PATH> Supplies the source .json.gz path.\n  \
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
        if e.0 == HELP_REQUESTED_SENTINEL {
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
impl Error for IngesterError {}

/// Dispatches to the selected execution mode.
fn run() -> Result<(), IngesterError> {
    match parse_program_mode_from_args()? {
        ProgramMode::Ingest { dump_path_override } => ingest_dump(dump_path_override),
        ProgramMode::Fragment {
            source_path,
            items_per_fragment,
        } => fragment_dump(source_path, items_per_fragment),
    }
}

/// Runs the existing ingestion pipeline.
fn ingest_dump(dump_path_override: Option<PathBuf>) -> Result<(), IngesterError> {
    info!("Starting ingestion");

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
    let on_fragment_open = Box::new(move |path: &Path| {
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

/// Runs fragmentation mode and exits without touching ingestion-specific state.
fn fragment_dump(source_path: PathBuf, items_per_fragment: usize) -> Result<(), IngesterError> {
    info!(
        "Starting fragmentation of {:?} with {} item(s) per fragment",
        source_path, items_per_fragment
    );

    let fragment_count = fragmenter::fragment_file(&source_path, items_per_fragment).map_err(|error| {
        IngesterError(format!(
            "Failed to fragment source file {:?}: {}",
            source_path, error
        ))
        .raise()
    })?;

    let output_dir = source_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("fragments");
    info!("Created {fragment_count} fragment(s) in {:?}", output_dir);
    Ok(())
}

