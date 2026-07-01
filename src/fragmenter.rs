//! Streaming fragmentation for gzip-compressed top-level JSON arrays.
//!
//! The fragmenter intentionally works on raw JSON element bytes rather than
//! deserializing elements into Rust structs. This keeps the implementation
//! suitable for very large dumps and avoids coupling fragmentation to the
//! domain model.

use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{cell::Cell, ffi::OsStr};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use log::info;

use exn::{ErrorExt, Result, ResultExt};

/// Errors that can occur while fragmenting a gzip-compressed JSON array.
#[derive(Debug)]
pub enum FragmentError {
    /// The caller requested a non-positive fragment size.
    InvalidFragmentSize,
    /// The input path does not exist.
    InputPathMissing(PathBuf),
    /// The input path exists but is not a regular file.
    InputPathNotFile(PathBuf),
    /// Opening the gzip-compressed input file failed.
    InputOpenFailed(PathBuf),
    /// Reading decompressed bytes from the input failed.
    InputReadFailed(PathBuf),
    /// Removing a pre-existing output directory failed.
    OutputDirectoryRemoveFailed(PathBuf),
    /// Creating the output directory failed.
    OutputDirectoryCreateFailed(PathBuf),
    /// Creating a fragment output file failed.
    OutputFileCreateFailed(PathBuf),
    /// Writing a fragment output file failed.
    OutputWriteFailed(PathBuf),
    /// The input did not begin with a top-level JSON array.
    TopLevelArrayExpected,
    /// The stream ended before the current JSON construct was complete.
    UnexpectedEof(&'static str),
    /// A delimiter or token required by the top-level array grammar was missing.
    UnexpectedToken(String),
    /// Non-whitespace data appeared after the closing top-level array bracket.
    TrailingContent(String),
}

impl core::fmt::Display for FragmentError {
    /// Formats the error in a user-readable form.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidFragmentSize => {
                write!(f, "items_per_fragment must be greater than 0")
            }
            Self::InputPathMissing(path) => write!(f, "input file not found: {path:?}"),
            Self::InputPathNotFile(path) => write!(f, "input path is not a file: {path:?}"),
            Self::InputOpenFailed(path) => {
                write!(f, "failed to open gzip-compressed input file: {path:?}")
            }
            Self::InputReadFailed(path) => write!(f, "failed to read input file: {path:?}"),
            Self::OutputDirectoryRemoveFailed(path) => {
                write!(f, "failed to remove existing output directory: {path:?}")
            }
            Self::OutputDirectoryCreateFailed(path) => {
                write!(f, "failed to create output directory: {path:?}")
            }
            Self::OutputFileCreateFailed(path) => {
                write!(f, "failed to create fragment file: {path:?}")
            }
            Self::OutputWriteFailed(path) => write!(f, "failed to write fragment file: {path:?}"),
            Self::TopLevelArrayExpected => {
                write!(f, "input JSON must start with a top-level array '['")
            }
            Self::UnexpectedEof(context) => {
                write!(f, "unexpected EOF while {context}")
            }
            Self::UnexpectedToken(description) => write!(f, "unexpected token: {description}"),
            Self::TrailingContent(snippet) => {
                write!(f, "unexpected trailing content after top-level array: {snippet}")
            }
        }
    }
}

impl std::error::Error for FragmentError {}

/// Counts how many compressed input bytes have been consumed by an inner reader.
struct CountingReader<R> {
    /// Wrapped reader that yields compressed bytes.
    inner: R,
    /// Shared byte counter updated after each successful read.
    bytes_read: Rc<Cell<u64>>,
}

impl<R> CountingReader<R> {
    /// Creates a new counting wrapper around `inner` that updates `bytes_read`.
    fn new(inner: R, bytes_read: Rc<Cell<u64>>) -> Self {
        Self { inner, bytes_read }
    }
}

impl<R: Read> Read for CountingReader<R> {
    /// Reads bytes from the wrapped reader and increments the shared counter.
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let bytes_read_now = self.inner.read(buf)?;
        self.bytes_read.set(
            self.bytes_read
                .get()
                .saturating_add(bytes_read_now as u64),
        );
        Ok(bytes_read_now)
    }
}

/// Streams raw JSON element bytes from a top-level JSON array.
struct RawJsonArrayReader<R: BufRead> {
    /// Underlying buffered reader for decompressed UTF-8 JSON bytes.
    reader: R,
    /// Whether the opening `[` has already been consumed.
    started: bool,
    /// Whether the closing `]` and any trailing whitespace have been consumed.
    finished: bool,
}

impl<R: BufRead> RawJsonArrayReader<R> {
    /// Creates a new array reader over an already-open buffered byte stream.
    fn new(reader: R) -> Self {
        Self {
            reader,
            started: false,
            finished: false,
        }
    }

    /// Reads the next raw JSON array element, or `None` once the array ends.
    fn next_value_bytes(&mut self) -> Result<Option<Vec<u8>>, FragmentError> {
        if self.finished {
            return Ok(None);
        }

        self.ensure_array_started()?;
        self.consume_ascii_whitespace()?;

        match self.peek_byte()? {
            Some(b']') => {
                self.read_byte()?;
                self.finished = true;
                self.ensure_only_trailing_whitespace()?;
                Ok(None)
            }
            Some(_) => {
                let value = self.read_json_value_bytes()?;
                self.consume_ascii_whitespace()?;
                match self.peek_byte()? {
                    Some(b',') => {
                        self.read_byte()?;
                        Ok(Some(value))
                    }
                    Some(b']') => {
                        self.read_byte()?;
                        self.finished = true;
                        self.ensure_only_trailing_whitespace()?;
                        Ok(Some(value))
                    }
                    Some(byte) => Err(FragmentError::UnexpectedToken(format!(
                        "expected ',' or ']' after array element, found {}",
                        describe_byte(byte)
                    ))
                    .raise()),
                    None => Err(FragmentError::UnexpectedEof("reading array delimiter").raise()),
                }
            }
            None => Err(FragmentError::UnexpectedEof("reading array elements").raise()),
        }
    }

    /// Consumes leading whitespace and the opening `[` exactly once.
    fn ensure_array_started(&mut self) -> Result<(), FragmentError> {
        if self.started {
            return Ok(());
        }

        self.consume_ascii_whitespace()?;
        match self.read_byte()? {
            Some(b'[') => {
                self.started = true;
                Ok(())
            }
            Some(_) => Err(FragmentError::TopLevelArrayExpected.raise()),
            None => Err(FragmentError::UnexpectedEof("reading top-level array start").raise()),
        }
    }

    /// Consumes ASCII whitespace from the current cursor position.
    fn consume_ascii_whitespace(&mut self) -> Result<(), FragmentError> {
        loop {
            let consumed_len = {
                let buffer = self
                    .reader
                    .fill_buf()
                    .or_raise(|| FragmentError::UnexpectedEof("accessing buffered input"))?;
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
    fn peek_byte(&mut self) -> Result<Option<u8>, FragmentError> {
        let buffer = self
            .reader
            .fill_buf()
            .or_raise(|| FragmentError::UnexpectedEof("peeking input bytes"))?;
        Ok(buffer.first().copied())
    }

    /// Reads and consumes one byte from the stream.
    fn read_byte(&mut self) -> Result<Option<u8>, FragmentError> {
        let byte = self.peek_byte()?;
        if byte.is_some() {
            self.reader.consume(1);
        }
        Ok(byte)
    }

    /// Reads one complete top-level JSON value as raw bytes.
    fn read_json_value_bytes(&mut self) -> Result<Vec<u8>, FragmentError> {
        let first = self
            .read_byte()?
            .ok_or_else(|| FragmentError::UnexpectedEof("reading array element"))?;
        let mut bytes = vec![first];

        match first {
            b'"' => {
                self.finish_string_literal(&mut bytes)?;
                Ok(bytes)
            }
            b'{' => {
                self.finish_nested_value(&mut bytes, b'}')?;
                Ok(bytes)
            }
            b'[' => {
                self.finish_nested_value(&mut bytes, b']')?;
                Ok(bytes)
            }
            b'-' | b'0'..=b'9' | b't' | b'f' | b'n' => {
                self.finish_primitive_value(&mut bytes)?;
                Ok(bytes)
            }
            other => Err(FragmentError::UnexpectedToken(format!(
                "invalid JSON value start {}",
                describe_byte(other)
            ))
            .raise()),
        }
    }

    /// Completes a JSON string literal whose opening quote is already in `bytes`.
    fn finish_string_literal(&mut self, bytes: &mut Vec<u8>) -> Result<(), FragmentError> {
        let mut escaped = false;

        loop {
            let byte = self
                .read_byte()?
                .ok_or_else(|| FragmentError::UnexpectedEof("reading string literal"))?;
            bytes.push(byte);

            if escaped {
                escaped = false;
                continue;
            }

            match byte {
                b'\\' => escaped = true,
                b'"' => return Ok(()),
                _ => {}
            }
        }
    }

    /// Completes a nested JSON object or array while tracking string escapes.
    fn finish_nested_value(
        &mut self,
        bytes: &mut Vec<u8>,
        root_closer: u8,
    ) -> Result<(), FragmentError> {
        let mut closers: Vec<u8> = vec![root_closer];
        let mut in_string = false;
        let mut escaped = false;

        while let Some(byte) = self.read_byte()? {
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
                b'{' => closers.push(b'}'),
                b'[' => closers.push(b']'),
                b'}' | b']' => {
                    let expected = closers.pop().ok_or_else(|| {
                        FragmentError::UnexpectedToken("encountered unmatched closing bracket".to_string())
                    })?;
                    if byte != expected {
                        return Err(FragmentError::UnexpectedToken(format!(
                            "mismatched closing delimiter {}, expected {}",
                            describe_byte(byte),
                            describe_byte(expected)
                        ))
                        .raise());
                    }
                    if closers.is_empty() {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }

        Err(FragmentError::UnexpectedEof("reading nested JSON value").raise())
    }

    /// Completes a primitive JSON value until the next array delimiter or whitespace.
    fn finish_primitive_value(&mut self, bytes: &mut Vec<u8>) -> Result<(), FragmentError> {
        loop {
            match self.peek_byte()? {
                Some(byte) if byte.is_ascii_whitespace() || byte == b',' || byte == b']' => {
                    return Ok(());
                }
                Some(byte) => {
                    self.read_byte()?;
                    bytes.push(byte);
                }
                None => {
                    return Err(FragmentError::UnexpectedEof("reading primitive JSON value").raise())
                }
            }
        }
    }

    /// Verifies that only trailing ASCII whitespace remains after the array ends.
    fn ensure_only_trailing_whitespace(&mut self) -> Result<(), FragmentError> {
        self.consume_ascii_whitespace()?;
        if let Some(byte) = self.peek_byte()? {
            return Err(FragmentError::TrailingContent(describe_byte(byte)).raise());
        }
        Ok(())
    }
}

/// Returns a short human-readable description for a single byte.
fn describe_byte(byte: u8) -> String {
    if byte.is_ascii_graphic() || byte == b' ' {
        format!("'{}'", byte as char)
    } else {
        format!("byte 0x{byte:02X}")
    }
}

/// Returns a short file-name label suitable for progress log messages.
fn fragment_label(path: &Path) -> &OsStr {
    path.file_name().unwrap_or(path.as_os_str())
}

/// Calculates completion percentage from compressed bytes read and total file size.
fn calculate_progress_percentage(read_bytes: u64, total_input_file_size: u64) -> f64 {
    if total_input_file_size == 0 {
        return 100.0;
    }

    ((read_bytes as f64 / total_input_file_size as f64) * 100.0).min(100.0)
}

/// Logs progress after one fragment has been fully written.
fn log_fragment_progress(fragment_path: &Path, read_bytes: u64, total_input_file_size: u64) {
    let percentage = calculate_progress_percentage(read_bytes, total_input_file_size);
    info!(
        "Completed fragment {:?}; progress {:.2}% ({}/{})",
        fragment_label(fragment_path),
        percentage,
        read_bytes,
        total_input_file_size
    );
}

/// Removes and recreates the `fragments` output directory next to `input_path`.
fn reset_output_dir(input_path: &Path) -> Result<PathBuf, FragmentError> {
    let output_dir = input_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("fragments");

    if output_dir.exists() {
        fs::remove_dir_all(&output_dir)
            .or_raise(|| FragmentError::OutputDirectoryRemoveFailed(output_dir.clone()))?;
    }
    fs::create_dir(&output_dir)
        .or_raise(|| FragmentError::OutputDirectoryCreateFailed(output_dir.clone()))?;
    Ok(output_dir)
}

/// Writes one gzipped fragment file containing the provided raw JSON elements.
fn write_fragment(
    output_dir: &Path,
    start_index: usize,
    end_index: usize,
    items: &[Vec<u8>],
) -> Result<PathBuf, FragmentError> {
    let file_name = format!("items_{start_index}_to_{end_index}.json.gz");
    let fragment_path = output_dir.join(&file_name);

    let file = fs::File::create(&fragment_path)
        .or_raise(|| FragmentError::OutputFileCreateFailed(fragment_path.clone()))?;
    let writer = BufWriter::new(file);
    let mut encoder = GzEncoder::new(writer, Compression::default());

    info!("Writing {}...", &file_name);
    encoder
        .write_all(b"[")
        .or_raise(|| FragmentError::OutputWriteFailed(fragment_path.clone()))?;
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            encoder
                .write_all(b",")
                .or_raise(|| FragmentError::OutputWriteFailed(fragment_path.clone()))?;
        }
        encoder
            .write_all(item)
            .or_raise(|| FragmentError::OutputWriteFailed(fragment_path.clone()))?;
    }
    encoder
        .write_all(b"]")
        .or_raise(|| FragmentError::OutputWriteFailed(fragment_path.clone()))?;
    encoder
        .finish()
        .or_raise(|| FragmentError::OutputWriteFailed(fragment_path.clone()))?;
    info!("Finished writing {}.", file_name);
    Ok(fragment_path)
}

/// Splits a gzip-compressed top-level JSON array and reports progress after each fragment.
fn fragment_file_with_progress<F>(
    input_path: &Path,
    items_per_fragment: usize,
    mut on_fragment_complete: F,
) -> Result<usize, FragmentError>
where
    F: FnMut(&Path, u64, u64),
{
    if items_per_fragment == 0 {
        return Err(FragmentError::InvalidFragmentSize.raise());
    }
    if !input_path.exists() {
        return Err(FragmentError::InputPathMissing(input_path.to_path_buf()).raise());
    }
    if !input_path.is_file() {
        return Err(FragmentError::InputPathNotFile(input_path.to_path_buf()).raise());
    }

    let total_input_file_size = fs::metadata(input_path)
        .or_raise(|| FragmentError::InputReadFailed(input_path.to_path_buf()))?
        .len();
    let output_dir = reset_output_dir(input_path)?;
    let file = fs::File::open(input_path)
        .or_raise(|| FragmentError::InputOpenFailed(input_path.to_path_buf()))?;
    let compressed_bytes_read = Rc::new(Cell::new(0_u64));
    let counting_reader = CountingReader::new(file, Rc::clone(&compressed_bytes_read));
    let decoder = GzDecoder::new(counting_reader);
    let reader = BufReader::new(decoder);
    let mut array_reader = RawJsonArrayReader::new(reader);

    let mut current_chunk: Vec<Vec<u8>> = Vec::with_capacity(items_per_fragment);
    let mut chunk_start_index: usize = 0;
    let mut last_index_in_chunk: usize = 0;
    let mut current_index: usize = 0;
    let mut written_fragments: usize = 0;

    loop {
        let next_item = array_reader.next_value_bytes()?;

        let Some(item_bytes) = next_item else {
            break;
        };

        if current_chunk.is_empty() {
            chunk_start_index = current_index;
        }
        last_index_in_chunk = current_index;
        current_chunk.push(item_bytes);
        current_index += 1;

        if current_chunk.len() >= items_per_fragment {
            let fragment_path = write_fragment(
                &output_dir,
                chunk_start_index,
                last_index_in_chunk,
                &current_chunk,
            )?;
            written_fragments += 1;
            on_fragment_complete(
                &fragment_path,
                compressed_bytes_read.get(),
                total_input_file_size,
            );
            current_chunk.clear();
        }
    }

    if !current_chunk.is_empty() {
        let fragment_path = write_fragment(
            &output_dir,
            chunk_start_index,
            last_index_in_chunk,
            &current_chunk,
        )?;
        written_fragments += 1;
        on_fragment_complete(
            &fragment_path,
            compressed_bytes_read.get(),
            total_input_file_size,
        );
    }

    Ok(written_fragments)
}

/// Splits a gzip-compressed top-level JSON array into smaller gzip fragments.
///
/// The output directory is recreated at `<input parent>/fragments`, matching the
/// Python utility's behavior. Each output file is named
/// `items_<start>_to_<end>.json.gz` using inclusive zero-based indices.
pub fn fragment_file(input_path: &Path, items_per_fragment: usize) -> Result<usize, FragmentError> {
    fragment_file_with_progress(input_path, items_per_fragment, |fragment_path, read_bytes, total_input_file_size| {
        log_fragment_progress(fragment_path, read_bytes, total_input_file_size);
    })
}

#[cfg(test)]
mod tests {
    use super::{calculate_progress_percentage, fragment_file, fragment_file_with_progress};
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::cell::RefCell;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Returns a unique temporary directory path for one test case.
    fn unique_temp_dir() -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);

        let nanos_since_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX_EPOCH")
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "spansh_ingester_fragmenter_{}_{}_{}",
            std::process::id(),
            nanos_since_epoch,
            counter
        ))
    }

    /// Writes UTF-8 JSON content to a gzip-compressed file.
    fn write_gzip_fixture(path: &Path, content: &str) {
        let file = std::fs::File::create(path).expect("fixture file should be creatable");
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder
            .write_all(content.as_bytes())
            .expect("fixture content should be writable");
        encoder.finish().expect("gzip writer should finish cleanly");
    }

    /// Reads a gzip-compressed text fixture into a UTF-8 string.
    fn read_gzip_text(path: &Path) -> String {
        let file = std::fs::File::open(path).expect("fixture should exist");
        let decoder = flate2::read::GzDecoder::new(file);
        let mut reader = std::io::BufReader::new(decoder);
        let mut output = String::new();
        use std::io::Read;
        reader
            .read_to_string(&mut output)
            .expect("gzip text should be readable");
        output
    }

    /// Removes a directory tree if it still exists.
    fn remove_dir_if_present(path: &Path) {
        if path.exists() {
            std::fs::remove_dir_all(path).expect("temporary test directory should be removable");
        }
    }

    /// Verifies that raw JSON elements are split into correctly named fragments.
    #[test]
    fn fragment_file_splits_top_level_array_without_deserializing_elements() {
        let temp_dir = unique_temp_dir();
        std::fs::create_dir_all(&temp_dir).expect("temporary directory should be creatable");
        let input_path = temp_dir.join("galaxy.json.gz");
        let input = concat!(
            "[\n",
            "  {\"id\":1,\"nested\":[1,{\"text\":\"a,]\\\"\"}]},\n",
            "  {\"id\":2,\"flag\":true},\n",
            "  {\"id\":3,\"name\":\"last\"}\n",
            "]"
        );
        write_gzip_fixture(&input_path, input);

        let fragment_count = fragment_file(&input_path, 2).expect("fragmentation should succeed");
        assert_eq!(fragment_count, 2, "expected two fragment files");

        let fragments_dir = temp_dir.join("fragments");
        let first_text = read_gzip_text(&fragments_dir.join("items_0_to_1.json.gz"));
        let second_text = read_gzip_text(&fragments_dir.join("items_2_to_2.json.gz"));

        assert_eq!(
            first_text,
            "[{\"id\":1,\"nested\":[1,{\"text\":\"a,]\\\"\"}]},{\"id\":2,\"flag\":true}]"
        );
        assert_eq!(second_text, "[{\"id\":3,\"name\":\"last\"}]");

        remove_dir_if_present(&temp_dir);
    }

    /// Verifies that an existing `fragments` directory is replaced before writing new output.
    #[test]
    fn fragment_file_recreates_existing_output_directory() {
        let temp_dir = unique_temp_dir();
        std::fs::create_dir_all(&temp_dir).expect("temporary directory should be creatable");
        let input_path = temp_dir.join("galaxy.json.gz");
        write_gzip_fixture(&input_path, "[{\"id\":1},{\"id\":2}]");

        let fragments_dir = temp_dir.join("fragments");
        std::fs::create_dir_all(&fragments_dir).expect("existing output dir should be creatable");
        std::fs::write(fragments_dir.join("stale.txt"), b"stale").expect("stale file should be writable");

        let fragment_count = fragment_file(&input_path, 1).expect("fragmentation should succeed");
        assert_eq!(fragment_count, 2, "expected one file per element");
        assert!(
            !fragments_dir.join("stale.txt").exists(),
            "stale content should be removed when recreating fragments dir"
        );

        remove_dir_if_present(&temp_dir);
    }

    /// Verifies that non-array input is rejected with a clear error.
    #[test]
    fn fragment_file_rejects_non_array_input() {
        let temp_dir = unique_temp_dir();
        std::fs::create_dir_all(&temp_dir).expect("temporary directory should be creatable");
        let input_path = temp_dir.join("galaxy.json.gz");
        write_gzip_fixture(&input_path, "{\"id\":1}");

        let error = fragment_file(&input_path, 2).expect_err("non-array input should fail");
        let error_text = error.to_string();
        assert!(
            error_text.contains("top-level array"),
            "expected top-level array error, got: {error_text}"
        );

        remove_dir_if_present(&temp_dir);
    }

    /// Verifies that progress updates are reported once per completed fragment.
    #[test]
    fn fragment_file_reports_progress_for_each_completed_fragment() {
        let temp_dir = unique_temp_dir();
        std::fs::create_dir_all(&temp_dir).expect("temporary directory should be creatable");
        let input_path = temp_dir.join("galaxy.json.gz");
        write_gzip_fixture(&input_path, "[{\"id\":1},{\"id\":2},{\"id\":3}]");

        let progress_events: Rc<RefCell<Vec<(String, u64, u64)>>> = Rc::new(RefCell::new(Vec::new()));
        let progress_events_for_cb = Rc::clone(&progress_events);

        let fragment_count = fragment_file_with_progress(&input_path, 2, |fragment_path, read_bytes, total_bytes| {
            progress_events_for_cb.borrow_mut().push((
                fragment_path
                    .file_name()
                    .expect("fragment file should have a name")
                    .to_string_lossy()
                    .into_owned(),
                read_bytes,
                total_bytes,
            ));
        })
        .expect("fragmentation should succeed");

        assert_eq!(fragment_count, 2, "expected two fragments for three items");

        let progress_events = progress_events.borrow();
        assert_eq!(progress_events.len(), 2, "expected one progress update per fragment");
        assert_eq!(progress_events[0].0, "items_0_to_1.json.gz");
        assert_eq!(progress_events[1].0, "items_2_to_2.json.gz");
        assert_eq!(
            progress_events[0].2,
            progress_events[1].2,
            "every progress event should reference the same total input size"
        );
        assert!(
            progress_events[0].1 <= progress_events[1].1,
            "compressed bytes read should be monotonic across fragments"
        );
        assert!(
            calculate_progress_percentage(progress_events[1].1, progress_events[1].2) > 0.0,
            "final progress percentage should be positive"
        );

        remove_dir_if_present(&temp_dir);
    }

    /// Verifies that progress percentage is capped at 100% for logging safety.
    #[test]
    fn calculate_progress_percentage_caps_at_one_hundred_percent() {
        assert_eq!(calculate_progress_percentage(0, 0), 100.0);
        assert_eq!(calculate_progress_percentage(50, 100), 50.0);
        assert_eq!(calculate_progress_percentage(150, 100), 100.0);
    }
}


