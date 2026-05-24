#!/usr/bin/env python3
"""Fragment a large gzipped JSON array into smaller gzipped JSON array files.

This script streams the input data and never loads the full JSON array into memory.
"""

from __future__ import annotations

import argparse
import gzip
import json
import shutil
import sys
from pathlib import Path
from typing import Any, Iterator, List, Tuple


def parse_args(argv: list[str]) -> argparse.Namespace:
    """Parse command-line arguments.

    Args:
        argv: Raw command-line arguments excluding the program name.

    Returns:
        Parsed arguments namespace.
    """
    parser = argparse.ArgumentParser(
        description=(
            "Split a gzipped JSON file containing a top-level array into "
            "multiple gzipped JSON fragments of n items each."
        )
    )
    parser.add_argument("input", help="Path to the source .json.gz file containing a top-level array")
    parser.add_argument("n_items", type=int, help="Maximum number of JSON array items per fragment")
    return parser.parse_args(argv)


def reset_output_dir(input_path: Path) -> Path:
    """Create (or fully recreate) the `fragments` output directory next to input.

    Args:
        input_path: Path to the source input file.

    Returns:
        Path to the recreated output directory.
    """
    output_dir = input_path.parent / "fragments"
    if output_dir.exists():
        shutil.rmtree(output_dir)
    output_dir.mkdir(parents=False, exist_ok=False)
    return output_dir


def _build_parse_context(buffer: str, pos: int, width: int = 120) -> str:
    """Build a short context snippet for parser error diagnostics.

    Args:
        buffer: Current parse buffer.
        pos: Current parse cursor position.
        width: Maximum snippet width to include.

    Returns:
        A compact snippet around the parse cursor.
    """
    start = max(0, pos - width // 2)
    end = min(len(buffer), start + width)
    snippet = buffer[start:end].replace("\n", "\\n")
    return snippet


def iter_top_level_array_items(input_path: Path, chunk_size: int = 1_048_576) -> Iterator[Tuple[int, Any]]:
    """Yield `(index, item)` pairs from a gzipped top-level JSON array.

    This function incrementally decodes array elements using `JSONDecoder.raw_decode`
    so very large files can be processed in streaming mode.

    Args:
        input_path: Path to a gzipped JSON file.
        chunk_size: Number of decompressed text characters to read per chunk.

    Yields:
        Tuples of `(zero_based_index, parsed_item)`.

    Raises:
        ValueError: If input is not a valid top-level JSON array.
    """
    if chunk_size <= 0:
        raise ValueError("chunk_size must be a positive integer")

    decoder = json.JSONDecoder()
    buffer = ""
    pos = 0
    eof = False

    def compact_buffer_if_needed() -> None:
        """Drop already-consumed text to keep memory usage bounded."""
        nonlocal buffer, pos
        if pos > chunk_size:
            buffer = buffer[pos:]
            pos = 0

    # Open once and define helpers that capture the file handle.
    with gzip.open(input_path, mode="rt", encoding="utf-8") as handle:

        def read_more_from_handle() -> bool:
            """Read another chunk of decompressed text into parse buffer."""
            nonlocal buffer, eof
            compact_buffer_if_needed()
            chunk = handle.read(chunk_size)
            if chunk == "":
                eof = True
                return False
            buffer += chunk
            return True

        def ensure_data_at_cursor() -> bool:
            """Ensure there is at least one character available at current cursor."""
            while pos >= len(buffer) and not eof:
                if not read_more_from_handle():
                    break
            return pos < len(buffer)

        def skip_whitespace() -> bool:
            """Advance cursor across JSON whitespace; return whether data remains."""
            nonlocal pos
            while True:
                while pos < len(buffer) and buffer[pos].isspace():
                    pos += 1
                if pos < len(buffer):
                    return True
                if eof:
                    return False
                read_more_from_handle()

        # Prime buffer and parse opening '['.
        read_more_from_handle()
        if not skip_whitespace():
            raise ValueError("Input is empty; expected top-level JSON array")
        if buffer[pos] != "[":
            raise ValueError("Input JSON must start with a top-level array '['")
        pos += 1

        index = 0
        while True:
            if not skip_whitespace():
                raise ValueError("Unexpected EOF while reading array elements")

            if buffer[pos] == "]":
                pos += 1
                break

            while True:
                try:
                    item, next_pos = decoder.raw_decode(buffer, pos)
                    pos = next_pos
                    break
                except json.JSONDecodeError as exc:
                    if eof:
                        context = _build_parse_context(buffer, pos)
                        raise ValueError(
                            f"Invalid JSON array element near position {pos}: {context}"
                        ) from exc
                    read_more_from_handle()
                    if not ensure_data_at_cursor() and eof:
                        context = _build_parse_context(buffer, pos)
                        raise ValueError(
                            f"Unexpected EOF while decoding element near position {pos}: {context}"
                        ) from exc

            yield index, item
            index += 1

            if not skip_whitespace():
                raise ValueError("Unexpected EOF after array element")

            if buffer[pos] == ",":
                pos += 1
                continue
            if buffer[pos] == "]":
                pos += 1
                break

            if eof:
                context = _build_parse_context(buffer, pos)
                raise ValueError(f"Expected ',' or ']' after array element, got: {context}")

            read_more_from_handle()

        # Only whitespace is allowed after top-level array.
        while True:
            while pos < len(buffer) and buffer[pos].isspace():
                pos += 1
            if pos < len(buffer):
                context = _build_parse_context(buffer, pos)
                raise ValueError(f"Unexpected trailing content after top-level array: {context}")
            if eof:
                break
            read_more_from_handle()


def write_fragment(output_dir: Path, start_index: int, end_index: int, items: List[Any]) -> Path:
    """Write a fragment as a gzipped JSON array file.

    Args:
        output_dir: Directory where fragment files are created.
        start_index: Inclusive start item index in original array.
        end_index: Inclusive end item index in original array.
        items: Parsed array items to serialize.

    Returns:
        Path to the written fragment file.
    """
    filename = f"items_{start_index}_to_{end_index}.json.gz"
    fragment_path = output_dir / filename
    with gzip.open(fragment_path, mode="wt", encoding="utf-8") as out:
        json.dump(items, out, ensure_ascii=False, separators=(",", ":"))
    return fragment_path


def fragment_file(input_path: Path, n_items: int) -> int:
    """Split the source gzipped JSON array into fragment files.

    Args:
        input_path: Path to the source `.json.gz` array file.
        n_items: Maximum number of elements per output fragment.

    Returns:
        Number of fragments created.

    Raises:
        FileNotFoundError: If input path does not exist.
        ValueError: If `n_items` is invalid or input JSON shape is invalid.
    """
    if n_items <= 0:
        raise ValueError("n_items must be a positive integer")
    if not input_path.exists():
        raise FileNotFoundError(f"Input file not found: {input_path}")
    if not input_path.is_file():
        raise ValueError(f"Input path is not a file: {input_path}")

    output_dir = reset_output_dir(input_path)

    current_chunk: list[Any] = []
    chunk_start_index = 0
    last_index_in_chunk = -1
    written = 0

    for index, item in iter_top_level_array_items(input_path):
        if not current_chunk:
            chunk_start_index = index
        current_chunk.append(item)
        last_index_in_chunk = index

        if len(current_chunk) >= n_items:
            write_fragment(output_dir, chunk_start_index, last_index_in_chunk, current_chunk)
            written += 1
            current_chunk = []

    if current_chunk:
        write_fragment(output_dir, chunk_start_index, last_index_in_chunk, current_chunk)
        written += 1

    return written


def main(argv: list[str] | None = None) -> int:
    """Program entry point.

    Args:
        argv: Optional argument list (defaults to `sys.argv[1:]`).

    Returns:
        Process exit code (0 for success, non-zero for failure).
    """
    args = parse_args(sys.argv[1:] if argv is None else argv)
    input_path = Path(args.input).expanduser().resolve()

    try:
        fragment_count = fragment_file(input_path, args.n_items)
    except Exception as exc:
        print(f"Error: {exc}", file=sys.stderr)
        return 1

    print(f"Created {fragment_count} fragment(s) in: {input_path.parent / 'fragments'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
