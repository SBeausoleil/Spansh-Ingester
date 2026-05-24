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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;

    use super::GalaxyDumpStreamReader;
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
}

