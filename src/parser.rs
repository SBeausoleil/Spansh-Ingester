/// Streaming JSON ingestion for large galaxy dumps.
use std::io::{BufRead, BufReader};
use std::path::Path;

use flate2::read::GzDecoder;

use crate::model::system::StarSystem;

use exn::{ErrorExt, Result, ResultExt};
use formatjson::format_json;

/// Errors that can occur while opening or streaming the galaxy dump.
#[derive(Debug)]
pub enum GalaxyReadError {
    /// Opening the dump file failed.
    OpenDumpFailed,
    /// Decoding the bytes buffer failed.
    DecodingFailed,
    /// Deserialization of the next system failed.
    ///
    /// When available, `raw_json` contains the full JSON object that failed to
    /// deserialize into `StarSystem`.
    DeserializeSystemFailed {
        /// Full JSON object payload for the failing system when known.
        raw_json: Option<String>,
    },
    /// Listing the fragment directory failed.
    FragmentDirectoryReadFailed(std::path::PathBuf),
    /// A fragment file name did not match the expected
    /// `items_<start>_to_<end>.json.gz` shape, or its integer indices were
    /// not parseable as `u64`.
    FragmentNameInvalid(String),
    /// The checkpoint references a fragment file that is not present in the
    /// configured fragment directory.
    ResumeFragmentMissing {
        /// Fragment file name recorded in the checkpoint.
        fragment_name: String,
        /// Directory that was searched.
        directory: std::path::PathBuf,
    },
}

impl core::fmt::Display for GalaxyReadError {
    /// Formats the error in a user-readable form.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OpenDumpFailed => write!(f, "failed to open galaxy dump"),
            Self::DecodingFailed => write!(f, "failed to decode byte buffer into UTF-8 string"),
            Self::DeserializeSystemFailed { raw_json } => {
                if let Some(raw_json) = raw_json {
                    write!(
                        f,
                        "failed to deserialize star system; payload: {raw_json}"
                    )
                } else {
                    write!(f, "failed to deserialize star system")
                }
            }
            Self::FragmentDirectoryReadFailed(path) => {
                write!(f, "failed to read fragment directory {path:?}")
            }
            Self::FragmentNameInvalid(name) => {
                write!(
                    f,
                    "fragment file name {name:?} does not match expected pattern \
                     items_<start>_to_<end>.json.gz"
                )
            }
            Self::ResumeFragmentMissing { fragment_name, directory } => {
                write!(
                    f,
                    "checkpoint references fragment {fragment_name:?} which is not present \
                     in directory {directory:?}"
                )
            }
        }
    }
}

impl core::error::Error for GalaxyReadError {}

/// A streaming reader for gzip-compressed JSON array files containing `StarSystem` objects.
///
/// This struct provides a true object-oriented interface where each call to `next_system()`
/// deserializes and returns exactly one `StarSystem` from the stream, making it suitable
/// for processing massive files without loading them entirely into memory.
///
/// The reader maintains the decompression state across calls, so the file handle and
/// decoder persist for the lifetime of the reader.
///
/// # Example
///
/// ```no_run
/// # use spansh_ingester::ingester::GalaxyDumpStreamReader;
/// let mut reader = GalaxyDumpStreamReader::new("galaxy.json.gz")?;
///
/// while let Ok(Some(system)) = reader.next_system() {
///     println!("System: {}", system.name);
///     // Process each system immediately without buffering
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct GalaxyDumpStreamReader {
    /// Source stream for the compressed JSON payload.
    reader: BufReader<GzDecoder<std::fs::File>>,
    /// Whether the envelope (`[` vs object stream) has been detected.
    envelope_detected: bool,
    /// Whether the input is a top-level JSON array.
    in_array: bool,
    /// Whether the stream has been fully consumed.
    finished: bool,
}

impl GalaxyDumpStreamReader {
    /// Creates a new streaming reader for the specified gzip-compressed JSON file.
    ///
    /// The file is expected to contain a JSON array at the top level with `StarSystem`
    /// objects as array elements, following the Spansh galaxy dump format.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the gzip-compressed JSON file
    ///
    /// # Returns
    ///
    /// A new `GalaxyDumpStreamReader` instance ready to stream and deserialize systems
    /// one at a time.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use spansh_ingester::ingester::GalaxyDumpStreamReader;
    /// let reader = GalaxyDumpStreamReader::new("galaxy.json.gz")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, GalaxyReadError> {
        let file = std::fs::File::open(path).or_raise(|| GalaxyReadError::OpenDumpFailed)?;
        let decoder = GzDecoder::new(file);
        let reader = BufReader::new(decoder);

        Ok(GalaxyDumpStreamReader {
            reader,
            envelope_detected: false,
            in_array: false,
            finished: false,
        })
    }

    /// Deserializes and returns the next `StarSystem` from the stream.
    ///
    /// This method reads and parses the next JSON object from the stream and deserializes
    /// it into a `StarSystem` struct. Each invocation processes exactly one system without
    /// buffering additional data beyond what's needed for the current record.
    ///
    /// The file pointer is advanced appropriately after each call, so sequential calls
    /// will process elements in order from the JSON array.
    ///
    /// # Returns
    ///
    /// - `Ok(Some(system))` if a system was successfully deserialized from the stream
    /// - `Ok(None)` if the end of the JSON array was reached (end of file)
    /// - `Err(e)` if deserialization failed for the current entry
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use spansh_ingester::ingester::GalaxyDumpStreamReader;
    /// let mut reader = GalaxyDumpStreamReader::new("galaxy.json.gz")?;
    ///
    /// loop {
    ///     match reader.next_system()? {
    ///         Some(system) => {
    ///             println!("Processing: {} at {}, {}, {}",
    ///                 system.name, system.coords.x, system.coords.y, system.coords.z);
    ///             // Insert into database, process data, etc.
    ///         }
    ///         None => break,  // End of file reached
    ///     }
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn next_system(&mut self) -> Result<Option<StarSystem>, GalaxyReadError> {
        if self.finished {
            return Ok(None);
        }

        self.ensure_envelope_detected()?;

        if self.in_array {
            self.consume_array_delimiters()?;
            if self.finished {
                return Ok(None);
            }
        } else {
            self.consume_ascii_whitespace()?;
            if self.peek_byte()?.is_none() {
                self.finished = true;
                return Ok(None);
            }
        }

        let raw_json = self.read_next_json_object()?;
        deserialize_system_json(raw_json).map(Some)
    }
}

impl GalaxyDumpStreamReader {
    /// Detects whether the stream is a top-level array or a raw object stream.
    fn ensure_envelope_detected(&mut self) -> Result<(), GalaxyReadError> {
        if self.envelope_detected {
            return Ok(());
        }

        self.consume_ascii_whitespace()?;
        match self.peek_byte()? {
            Some(b'[') => {
                self.read_byte()?;
                self.in_array = true;
            }
            Some(_) => {
                self.in_array = false;
            }
            None => {
                self.finished = true;
            }
        }

        self.envelope_detected = true;
        Ok(())
    }

    /// For array envelopes, consumes separators and closing bracket before the next element.
    fn consume_array_delimiters(&mut self) -> Result<(), GalaxyReadError> {
        loop {
            self.consume_ascii_whitespace()?;
            match self.peek_byte()? {
                Some(b',') => {
                    self.read_byte()?;
                }
                Some(b']') => {
                    self.read_byte()?;
                    self.finished = true;
                    return Ok(());
                }
                Some(_) => return Ok(()),
                None => {
                    self.finished = true;
                    return Ok(());
                }
            }
        }
    }

    /// Consumes ASCII whitespace in the source stream.
    fn consume_ascii_whitespace(&mut self) -> Result<(), GalaxyReadError> {
        loop {
            let consumed_len = {
                let buffer = self
                    .reader
                    .fill_buf()
                    .or_raise(|| GalaxyReadError::OpenDumpFailed)?;
                if buffer.is_empty() {
                    return Ok(());
                }
                buffer
                    .iter()
                    .take_while(|byte| byte.is_ascii_whitespace())
                    .count()
            };

            if consumed_len == 0 {
                return Ok(());
            }

            self.reader.consume(consumed_len);
        }
    }

    /// Peeks one byte from the stream without consuming it.
    fn peek_byte(&mut self) -> Result<Option<u8>, GalaxyReadError> {
        let buffer = self
            .reader
            .fill_buf()
            .or_raise(|| GalaxyReadError::OpenDumpFailed)?;
        Ok(buffer.first().copied())
    }

    /// Reads and consumes one byte from the stream.
    fn read_byte(&mut self) -> Result<Option<u8>, GalaxyReadError> {
        let byte = self.peek_byte()?;
        if byte.is_some() {
            self.reader.consume(1);
        }
        Ok(byte)
    }

    /// Reads one full JSON object from the stream and returns its raw string.
    fn read_next_json_object(&mut self) -> Result<String, GalaxyReadError> {
        let first = self.read_byte()?.ok_or_else(|| {
            GalaxyReadError::DeserializeSystemFailed {
                raw_json: None,
            }
        })?;

        if first != b'{' {
            let unexpected = String::from_utf8_lossy(&[first]).to_string();
            return Err(
                GalaxyReadError::DeserializeSystemFailed {
                    raw_json: Some(format_json(&unexpected).unwrap_or(unexpected)),
                }
                .raise(),
            );
        }

        // Smallest have roughly 600 bytes, but they can easily grow to 30k bytes
        let mut bytes: Vec<u8> = Vec::with_capacity(5_000);
        bytes.push(first);
        let mut depth: i64 = 1;
        let mut in_string = false;
        let mut escaped = false;

        while depth > 0 {
            let byte = self.read_byte()?.ok_or_else(|| {
                let str = String::from_utf8_lossy(&bytes).to_string();

                GalaxyReadError::DeserializeSystemFailed {
                    raw_json: Some(format_json(&str).unwrap_or(str)),
                }
            })?;
            bytes.push(byte);

            if in_string {
                if escaped {
                    escaped = false;
                    continue;
                }

                match byte {
                    b'\\' => escaped = true,
                    b'"' => in_string = false,
                    _ => {}
                }
                continue;
            }

            match byte {
                b'"' => in_string = true,
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
        }

        String::from_utf8(bytes).or_raise(|| GalaxyReadError::DecodingFailed)
    }
}

/// Converts one raw JSON object into `StarSystem` and reports the full payload on failure.
fn deserialize_system_json(raw_json: String) -> Result<StarSystem, GalaxyReadError> {
    serde_json::from_str::<StarSystem>(&raw_json).or_raise(|| GalaxyReadError::DeserializeSystemFailed {
        raw_json: Some(format_json(&raw_json).unwrap_or(raw_json)),
    })
}

/// Parses the `<start>` integer out of a fragment file name shaped like
/// `items_<start>_to_<end>.json.gz`.
///
/// Used both to validate fragment names and to sort fragments numerically
/// (lexicographic order would mis-rank `items_2_…` against `items_10_…`).
pub fn fragment_index_from_name(file_name: &str) -> Result<u64, GalaxyReadError> {
    // Strict shape check: must start with `items_`, end with `.json.gz`, and
    // contain a `_to_` infix between two non-empty integer literals.
    let stripped_prefix = file_name
        .strip_prefix("items_")
        .ok_or_else(|| GalaxyReadError::FragmentNameInvalid(file_name.to_string()))?;
    let stripped_suffix = stripped_prefix
        .strip_suffix(".json.gz")
        .ok_or_else(|| GalaxyReadError::FragmentNameInvalid(file_name.to_string()))?;
    let (start_str, end_str) = stripped_suffix
        .split_once("_to_")
        .ok_or_else(|| GalaxyReadError::FragmentNameInvalid(file_name.to_string()))?;

    if start_str.is_empty() || end_str.is_empty() {
        return Err(GalaxyReadError::FragmentNameInvalid(file_name.to_string()).raise());
    }
    // Ensure both halves are valid `u64`; the `end` value is not used for
    // ordering but its validity guards against accidentally accepting names
    // such as `items_1_to_foo.json.gz`.
    let start: u64 = start_str
        .parse::<u64>()
        .or_raise(|| GalaxyReadError::FragmentNameInvalid(file_name.to_string()))?;
    let _end: u64 = end_str
        .parse::<u64>()
        .or_raise(|| GalaxyReadError::FragmentNameInvalid(file_name.to_string()))?;
    Ok(start)
}

/// Lists every `items_<start>_to_<end>.json.gz` file inside `directory`,
/// sorted by ascending `<start>` index.
///
/// Files whose names do not match the fragment naming pattern are silently
/// ignored so unrelated artifacts (READMEs, checksums, etc.) sharing the
/// directory do not abort startup.
pub fn list_fragments(
    directory: &Path,
) -> Result<Vec<std::path::PathBuf>, GalaxyReadError> {
    let entries = std::fs::read_dir(directory)
        .or_raise(|| GalaxyReadError::FragmentDirectoryReadFailed(directory.to_path_buf()))?;

    let mut indexed: Vec<(u64, std::path::PathBuf)> = Vec::new();
    for entry in entries {
        let entry = entry.or_raise(|| {
            GalaxyReadError::FragmentDirectoryReadFailed(directory.to_path_buf())
        })?;
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        match fragment_index_from_name(file_name) {
            Ok(index) => indexed.push((index, path)),
            Err(_) => {
                // Not a fragment file: skip without aborting.
                continue;
            }
        }
    }

    indexed.sort_by_key(|(index, _)| *index);
    Ok(indexed.into_iter().map(|(_, path)| path).collect())
}

/// Streams `StarSystem`s sequentially across every fragment file in a
/// directory, delegating per-fragment work to [`GalaxyDumpStreamReader`].
///
/// Fragments are processed in ascending order of their `<start>` index. When
/// the current fragment is exhausted, the next one is opened automatically
/// and the caller-supplied `on_fragment_open` callback is invoked with the
/// just-opened path, enabling per-fragment checkpoint persistence.
///
/// All deserialization errors raised by the underlying
/// [`GalaxyDumpStreamReader`] (including the full failing JSON payload) are
/// propagated unchanged.
pub struct FragmentedGalaxyReader {
    /// Fragment file paths to ingest, in processing order.
    fragments: Vec<std::path::PathBuf>,
    /// Index into `fragments` of the fragment currently being read.
    cursor: usize,
    /// Inner reader for the active fragment, lazily opened.
    current: Option<GalaxyDumpStreamReader>,
    /// Fired immediately after a new fragment has been opened, with its full path.
    on_fragment_open: Box<dyn FnMut(&Path)>,
}

impl FragmentedGalaxyReader {
    /// Creates a new directory-level reader.
    ///
    /// * `directory` is scanned via [`list_fragments`].
    /// * `resume_from` is an optional fragment file name (not full path)
    ///   recorded by a previous run; when present, fragments strictly before
    ///   it (by numeric index) are skipped. The named fragment is reprocessed
    ///   from its beginning — per-fragment granularity is intentional and
    ///   safe because the DAO upserts on natural keys.
    /// * `on_fragment_open` is invoked **after** each fragment is opened
    ///   (including the first) so callers can persist progress.
    ///
    /// Returns an error if the directory cannot be listed, if `resume_from`
    /// is provided but does not match any fragment present in `directory`,
    /// or if `resume_from` itself is not a valid fragment name.
    pub fn new(
        directory: &Path,
        resume_from: Option<&str>,
        on_fragment_open: Box<dyn FnMut(&Path)>,
    ) -> Result<Self, GalaxyReadError> {
        let all_fragments = list_fragments(directory)?;

        let fragments = match resume_from {
            None => all_fragments,
            Some(name) => {
                let resume_index = fragment_index_from_name(name)?;
                let starting_position = all_fragments
                    .iter()
                    .position(|path| {
                        path.file_name()
                            .and_then(|n| n.to_str())
                            .map(|n| n == name)
                            .unwrap_or(false)
                    })
                    .ok_or_else(|| GalaxyReadError::ResumeFragmentMissing {
                        fragment_name: name.to_string(),
                        directory: directory.to_path_buf(),
                    })?;
                // Defensive cross-check: the located file must agree with the
                // numeric ordering used elsewhere.
                debug_assert_eq!(
                    fragment_index_from_name(
                        all_fragments[starting_position]
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or_default()
                    )
                    .ok(),
                    Some(resume_index)
                );
                all_fragments.into_iter().skip(starting_position).collect()
            }
        };

        Ok(Self {
            fragments,
            cursor: 0,
            current: None,
            on_fragment_open,
        })
    }

    /// Returns the next `StarSystem` across all remaining fragments, or
    /// `Ok(None)` once every fragment has been fully consumed.
    ///
    /// Inner errors — including
    /// [`GalaxyReadError::DeserializeSystemFailed`] with its payload — are
    /// propagated as-is. An unreadable fragment (failed open) aborts the
    /// whole iteration so missing data cannot go unnoticed.
    pub fn next_system(&mut self) -> Result<Option<StarSystem>, GalaxyReadError> {
        loop {
            if self.current.is_none() {
                if self.cursor >= self.fragments.len() {
                    return Ok(None);
                }
                let path = self.fragments[self.cursor].clone();
                let reader = GalaxyDumpStreamReader::new(&path)?;
                self.current = Some(reader);
                (self.on_fragment_open)(&path);
            }

            // Unwrap is sound: branch above just populated `self.current`.
            let inner = self.current.as_mut().expect("inner reader must be set");
            match inner.next_system()? {
                Some(system) => return Ok(Some(system)),
                None => {
                    // Current fragment exhausted: advance and loop to open
                    // the next one on the following iteration.
                    self.current = None;
                    self.cursor += 1;
                }
            }
        }
    }

    /// Returns the file name of the fragment currently being processed, if any.
    ///
    /// Useful for callers that want to record the *next* fragment in the
    /// checkpoint at shutdown time.
    pub fn current_fragment_name(&self) -> Option<&str> {
        self.fragments
            .get(self.cursor)
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;

    use super::GalaxyDumpStreamReader;
    use super::{FragmentedGalaxyReader, fragment_index_from_name, list_fragments};
    use crate::model::system::GalaxyDump;

    /// Creates a unique temporary file path for test fixtures.
    fn unique_temp_gz_path() -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);

        let nanos_since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX_EPOCH")
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let file_name = format!(
            "spansh_ingester_test_{}_{}_{}.json.gz",
            std::process::id(),
            nanos_since_epoch,
            counter
        );
        std::env::temp_dir().join(file_name)
    }

    /// Writes provided UTF-8 JSON content into a gzip-compressed file.
    fn write_gzip_fixture(path: &Path, content: &str) {
        let file = std::fs::File::create(path).expect("test fixture file should be creatable");
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder
            .write_all(content.as_bytes())
            .expect("gzip fixture content should be writable");
        encoder.finish().expect("gzip encoder should finish cleanly");
    }

    /// Removes a test fixture if it exists.
    fn remove_fixture_if_present(path: &Path) {
        if path.exists() {
            std::fs::remove_file(path).expect("test fixture should be removable");
        }
    }

    /// Returns an absolute path for a file located at the crate root.
    fn crate_root_file_path(file_name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file_name)
    }

    /// Verifies that newline-delimited JSON objects in a `.gz` file are parsed iteratively.
    ///
    /// This test covers the real-world failure mode where a one-shot parse reports
    /// `trailing characters at line ...` after the first object.
    #[test]
    fn reads_multiple_systems_from_gz_ndjson_stream() {
        let fixture_path = unique_temp_gz_path();
        let fixture = concat!(
            "{\"id64\":1,\"name\":\"Sol\",\"coords\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"date\":\"2026-01-01 00:00:00+00\",\"bodies\":[]}\n",
            "{\"id64\":2,\"name\":\"Achenar\",\"coords\":{\"x\":1.0,\"y\":2.0,\"z\":3.0},\"date\":\"2026-01-01 00:00:01+00\",\"bodies\":[]}\n"
        );
        write_gzip_fixture(&fixture_path, fixture);

        let mut reader = GalaxyDumpStreamReader::new(&fixture_path)
            .expect("reader should open a valid gzip NDJSON fixture");

        let first = reader
            .next_system()
            .expect("first system should parse")
            .expect("first system should exist");
        assert_eq!(first.id64, 1);
        assert_eq!(first.name, "Sol");

        let second = reader
            .next_system()
            .expect("second system should parse")
            .expect("second system should exist");
        assert_eq!(second.id64, 2);
        assert_eq!(second.name, "Achenar");

        let end = reader
            .next_system()
            .expect("end-of-stream should not be treated as an error");
        assert!(end.is_none(), "reader should report EOF as None");

        remove_fixture_if_present(&fixture_path);
    }

    /// Verifies that opening a missing `.gz` file returns the expected open error.
    #[test]
    fn returns_open_error_for_missing_gz_file() {
        let missing_path = unique_temp_gz_path();
        remove_fixture_if_present(&missing_path);

        let result = GalaxyDumpStreamReader::new(&missing_path);
        let error_text = match result {
            Ok(_) => panic!("opening a missing file should fail"),
            Err(error) => error.to_string(),
        };
        assert!(
            error_text.contains("failed to open galaxy dump"),
            "expected open error message, got: {error_text}"
        );
    }

    /// Verifies that malformed JSON content maps to deserialization errors.
    #[test]
    fn returns_deserialize_error_for_invalid_json_payload() {
        let fixture_path = unique_temp_gz_path();
        write_gzip_fixture(&fixture_path, "not valid json");

        let mut reader = GalaxyDumpStreamReader::new(&fixture_path)
            .expect("reader should open fixture even if payload is invalid JSON");
        let result = reader.next_system();
        let error_text = match result {
            Ok(_) => panic!("invalid JSON should produce a deserialization error"),
            Err(error) => error.to_string(),
        };
        assert!(
            error_text.contains("failed to deserialize star system"),
            "expected deserialize error message, got: {error_text}"
        );

        remove_fixture_if_present(&fixture_path);
    }

    /// Verifies that model deserialization errors include the full failing JSON payload.
    #[test]
    fn includes_failing_payload_when_system_shape_is_invalid() {
        let fixture_path = unique_temp_gz_path();
        let invalid_system_json =
            "{\"id64\":\"not-a-number\",\"name\":\"Bad System\",\"coords\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"date\":\"2026-01-01 00:00:00+00\",\"bodies\":[]}\n";
        write_gzip_fixture(&fixture_path, invalid_system_json);

        let mut reader = GalaxyDumpStreamReader::new(&fixture_path)
            .expect("reader should open fixture with structurally invalid system payload");
        let result = reader.next_system();
        let error_text = match result {
            Ok(_) => panic!("invalid system payload should produce a deserialization error"),
            Err(error) => error.to_string(),
        };

        assert!(
            error_text.contains("failed to deserialize star system"),
            "expected deserialize error message, got: {error_text}"
        );
        assert!(
            error_text.contains("\"name\":\"Bad System\""),
            "expected failing JSON payload in error text, got: {error_text}"
        );
        assert!(
            error_text.contains("\"id64\":\"not-a-number\""),
            "expected failing JSON payload in error text, got: {error_text}"
        );

        remove_fixture_if_present(&fixture_path);
    }

    /// Verifies that array-mode failures report only the failing element payload.
    #[test]
    fn includes_only_failing_element_payload_for_array_input() {
        let fixture_path = unique_temp_gz_path();
        let fixture = concat!(
            "[",
            "{\"id64\":1,\"name\":\"Good System\",\"coords\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"date\":\"2026-01-01 00:00:00+00\",\"bodies\":[]}",
            ",",
            "{\"id64\":\"not-a-number\",\"name\":\"Bad System In Array\",\"coords\":{\"x\":1.0,\"y\":2.0,\"z\":3.0},\"date\":\"2026-01-01 00:00:01+00\",\"bodies\":[]}",
            "]"
        );
        write_gzip_fixture(&fixture_path, fixture);

        let mut reader = GalaxyDumpStreamReader::new(&fixture_path)
            .expect("reader should open array fixture with one invalid element");

        let first = reader
            .next_system()
            .expect("first array element should parse")
            .expect("first array element should exist");
        assert_eq!(first.id64, 1);
        assert_eq!(first.name, "Good System");

        let result = reader.next_system();
        let error_text = match result {
            Ok(_) => panic!("second array element should fail to deserialize"),
            Err(error) => error.to_string(),
        };

        assert!(
            error_text.contains("\"name\":\"Bad System In Array\""),
            "expected failing element payload in error text, got: {error_text}"
        );
        assert!(
            !error_text.contains("\"name\":\"Good System\""),
            "error should not contain other array elements, got: {error_text}"
        );

        remove_fixture_if_present(&fixture_path);
    }

    /// Verifies that the full repository `sample.json.gz` stream is parsed end-to-end.
    ///
    /// The test validates both completeness (same number of systems as `sample.json`)
    /// and ordering/identity (`id64`) to ensure iterative parsing does not skip or
    /// duplicate entries.
    #[test]
    fn parses_entire_sample_json_gz_file() {
        let sample_json_path = crate_root_file_path("sample.json");
        let sample_json_gz_path = crate_root_file_path("sample.json.gz");

        let sample_json = std::fs::read_to_string(&sample_json_path)
            .expect("sample.json should be readable from crate root");
        let expected_dump: GalaxyDump = serde_json::from_str(&sample_json)
            .expect("sample.json should deserialize into GalaxyDump");
        assert!(
            !expected_dump.is_empty(),
            "sample.json should contain at least one system"
        );

        let expected_ids: Vec<u64> = expected_dump.iter().map(|system| system.id64).collect();

        let mut reader = GalaxyDumpStreamReader::new(&sample_json_gz_path)
            .expect("sample.json.gz should open for iterative parsing");
        let mut streamed_ids: Vec<u64> = Vec::with_capacity(expected_ids.len());

        loop {
            match reader
                .next_system()
                .expect("iterative parse should succeed for the whole sample.json.gz")
            {
                Some(system) => streamed_ids.push(system.id64),
                None => break,
            }
        }

        assert_eq!(
            streamed_ids.len(),
            expected_ids.len(),
            "sample.json.gz should produce the same number of systems as sample.json"
        );
        assert_eq!(
            streamed_ids, expected_ids,
            "sample.json.gz iterative parsing should preserve full system ordering and identity"
        );
    }

    /// Verifies that `fragment_index_from_name` accepts well-formed names and
    /// rejects malformed ones.
    #[test]
    fn fragment_index_from_name_parses_and_validates() {
        assert_eq!(fragment_index_from_name("items_0_to_1.json.gz").unwrap(), 0);
        assert_eq!(fragment_index_from_name("items_42_to_43.json.gz").unwrap(), 42);
        assert_eq!(fragment_index_from_name("items_1000_to_1001.json.gz").unwrap(), 1000);

        for bad in [
            "system_1_to_2.json.gz",          // wrong prefix
            "items_1_to_2.json",              // wrong suffix
            "items_to_2.json.gz",             // missing start
            "items_1_to_.json.gz",            // missing end
            "items_a_to_2.json.gz",           // non-numeric start
            "items_1_to_b.json.gz",           // non-numeric end
            "items_-1_to_2.json.gz",          // negative start not allowed
        ] {
            assert!(
                fragment_index_from_name(bad).is_err(),
                "expected {bad:?} to be rejected"
            );
        }
    }

    /// Verifies that `list_fragments` sorts numerically (not lexicographically)
    /// and skips unrelated files in the directory.
    #[test]
    fn list_fragments_sorts_numerically_and_skips_unrelated_files() {
        let dir = std::env::temp_dir().join(format!(
            "spansh_ingester_fragments_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        for name in [
            "items_10_to_11.json.gz",
            "items_2_to_3.json.gz",
            "items_100_to_101.json.gz",
            "README.md",                // ignored
            "items_bad.json.gz",        // ignored (malformed)
        ] {
            std::fs::write(dir.join(name), b"placeholder").unwrap();
        }

        let result = list_fragments(&dir).expect("listing should succeed");
        let names: Vec<String> = result
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec![
                "items_2_to_3.json.gz".to_string(),
                "items_10_to_11.json.gz".to_string(),
                "items_100_to_101.json.gz".to_string(),
            ]
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Verifies that the `FragmentedGalaxyReader` concatenates systems from
    /// multiple fragments in numeric order, invokes its open callback for
    /// every fragment, and honors a `resume_from` hint by skipping earlier
    /// fragments.
    #[test]
    fn fragmented_reader_iterates_in_order_and_supports_resume() {
        let dir = std::env::temp_dir().join(format!(
            "spansh_ingester_frag_reader_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        // Use intentionally-non-lexicographic indices to assert numeric sort.
        let fragment_payloads: &[(&str, &[u64])] = &[
            ("items_2_to_3.json.gz", &[2, 3]),
            ("items_10_to_11.json.gz", &[10, 11]),
            ("items_100_to_101.json.gz", &[100, 101]),
        ];
        for (name, ids) in fragment_payloads {
            let mut body = String::new();
            for id in *ids {
                body.push_str(&format!(
                    "{{\"id64\":{id},\"name\":\"S{id}\",\"coords\":{{\"x\":0.0,\"y\":0.0,\"z\":0.0}},\"date\":\"2026-01-01 00:00:00+00\",\"bodies\":[]}}\n"
                ));
            }
            write_gzip_fixture(&dir.join(name), &body);
        }

        // First pass: full iteration captures every system and every callback.
        let opened: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let opened_cb = std::rc::Rc::clone(&opened);
        let mut reader = FragmentedGalaxyReader::new(
            &dir,
            None,
            Box::new(move |path| {
                opened_cb.borrow_mut().push(
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                );
            }),
        )
        .expect("reader construction should succeed");

        let mut ids: Vec<u64> = Vec::new();
        while let Some(system) = reader.next_system().expect("iteration should succeed") {
            ids.push(system.id64);
        }
        assert_eq!(ids, vec![2_u64, 3, 10, 11, 100, 101]);
        assert_eq!(
            *opened.borrow(),
            vec![
                "items_2_to_3.json.gz".to_string(),
                "items_10_to_11.json.gz".to_string(),
                "items_100_to_101.json.gz".to_string(),
            ]
        );

        // Second pass: resume from the middle fragment.
        let opened2: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let opened2_cb = std::rc::Rc::clone(&opened2);
        let mut resumed = FragmentedGalaxyReader::new(
            &dir,
            Some("items_10_to_11.json.gz"),
            Box::new(move |path| {
                opened2_cb.borrow_mut().push(
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                );
            }),
        )
        .expect("resumed reader construction should succeed");
        let mut resumed_ids: Vec<u64> = Vec::new();
        while let Some(system) =
            resumed.next_system().expect("resumed iteration should succeed")
        {
            resumed_ids.push(system.id64);
        }
        assert_eq!(resumed_ids, vec![10_u64, 11, 100, 101]);
        assert_eq!(
            *opened2.borrow(),
            vec![
                "items_10_to_11.json.gz".to_string(),
                "items_100_to_101.json.gz".to_string(),
            ]
        );

        // Resuming from an unknown fragment must error.
        let unknown = FragmentedGalaxyReader::new(
            &dir,
            Some("items_999_to_1000.json.gz"),
            Box::new(|_| {}),
        );
        assert!(unknown.is_err(), "missing resume fragment must abort");

        std::fs::remove_dir_all(&dir).ok();
    }
}

