#!/usr/bin/env python3
"""Extract the first N elements from a gzip-compressed JSON array file.

Usage:
    python extract_first_elements.py <source_path> <N> <output_path>
"""

from __future__ import annotations

import gzip
import json
import os
import sys
from json import JSONDecodeError
from pathlib import Path
from typing import Any, Iterator, TextIO


class JsonArrayStreamError(Exception):
    """Raised when the source stream is not a valid JSON array."""


def expand_user_path(raw_path: str) -> Path:
    """Return an absolute path with user-home and environment expansions applied.

    Supports Linux-style home notation such as ``~/...`` on all platforms.
    """
    expanded = os.path.expandvars(os.path.expanduser(raw_path))
    return Path(expanded).resolve()


def _parse_next_json_value(
    decoder: json.JSONDecoder,
    buffer: str,
    start_index: int,
    source: TextIO,
    chunk_size: int,
) -> tuple[Any, str, int, bool]:
    """Parse one JSON value from ``buffer`` at ``start_index``, reading more as needed.

    Returns:
        A tuple ``(value, updated_buffer, end_index, reached_eof)``.
    """
    reached_eof = False

    while True:
        try:
            value, end_index = decoder.raw_decode(buffer, start_index)
            return value, buffer, end_index, reached_eof
        except JSONDecodeError:
            chunk = source.read(chunk_size)
            if chunk == "":
                reached_eof = True
                raise
            buffer += chunk


def iter_json_array_elements(source: TextIO, chunk_size: int = 1024 * 64) -> Iterator[Any]:
    """Yield elements from a JSON array without loading the whole file into memory.

    The input must contain a top-level JSON array.
    """
    if chunk_size <= 0:
        raise ValueError("chunk_size must be greater than 0")

    decoder = json.JSONDecoder()
    buffer = ""
    index = 0
    reached_eof = False

    def fill_buffer() -> None:
        """Append one chunk to the buffer when more data is needed."""
        nonlocal buffer, reached_eof
        if reached_eof:
            return
        chunk = source.read(chunk_size)
        if chunk == "":
            reached_eof = True
            return
        buffer += chunk

    def skip_whitespace() -> None:
        """Move ``index`` to the next non-whitespace character."""
        nonlocal index
        while True:
            while index < len(buffer) and buffer[index].isspace():
                index += 1
            if index < len(buffer) or reached_eof:
                return
            fill_buffer()

    def peek_char() -> str | None:
        """Return the current character, loading more data when needed."""
        while index >= len(buffer) and not reached_eof:
            fill_buffer()
        if index >= len(buffer):
            return None
        return buffer[index]

    def compact_buffer() -> None:
        """Drop consumed buffer data to keep memory bounded."""
        nonlocal buffer, index
        if index > chunk_size:
            buffer = buffer[index:]
            index = 0

    skip_whitespace()
    ch = peek_char()
    if ch != "[":
        raise JsonArrayStreamError("Top-level JSON value must be an array.")
    index += 1

    skip_whitespace()
    ch = peek_char()
    if ch == "]":
        index += 1
        return

    while True:
        skip_whitespace()
        if peek_char() is None:
            raise JsonArrayStreamError("Unexpected EOF while reading array element.")

        try:
            value, buffer, end_index, reached_eof = _parse_next_json_value(
                decoder=decoder,
                buffer=buffer,
                start_index=index,
                source=source,
                chunk_size=chunk_size,
            )
        except JSONDecodeError as error:
            raise JsonArrayStreamError(
                f"Invalid JSON while decoding array element at char {index}: {error.msg}"
            ) from error

        index = end_index
        yield value
        compact_buffer()

        skip_whitespace()
        ch = peek_char()
        if ch == ",":
            index += 1
            continue
        if ch == "]":
            index += 1
            break

        if ch is None:
            raise JsonArrayStreamError("Unexpected EOF while reading array delimiter.")
        raise JsonArrayStreamError(
            f"Expected ',' or ']' after array element, found '{ch}'."
        )


def _indent_multiline_json(json_text: str, indent: str = "  ") -> str:
    """Indent each line in a multi-line JSON string by ``indent``."""
    return "\n".join(f"{indent}{line}" for line in json_text.splitlines())


def extract_first_elements(source_path: Path, count: int, output_path: Path) -> int:
    """Extract up to ``count`` elements from a gzip JSON-array source into ``output_path``.

    Returns:
        The number of elements actually written.
    """
    if count < 0:
        raise ValueError("count must be greater than or equal to 0")

    output_path.parent.mkdir(parents=True, exist_ok=True)

    written = 0
    with gzip.open(source_path, mode="rt", encoding="utf-8") as source_file:
        with output_path.open(mode="w", encoding="utf-8", newline="\n") as output_file:
            output_file.write("[\n")
            for element in iter_json_array_elements(source_file):
                if written >= count:
                    break
                if written > 0:
                    output_file.write(",\n")

                # Pretty-print each extracted element while preserving stream processing.
                pretty_element = json.dumps(element, ensure_ascii=False, indent=2)
                output_file.write(_indent_multiline_json(pretty_element, indent="  "))
                written += 1

            output_file.write("\n]\n")

    return written


def parse_args(argv: list[str]) -> tuple[Path, int, Path]:
    """Parse and validate command-line arguments for the extraction script."""
    if len(argv) != 4:
        raise ValueError(
            "Usage: python extract_first_elements.py <source_path> <N> <output_path>"
        )

    source_path = expand_user_path(argv[1])
    output_path = expand_user_path(argv[3])

    if not source_path.exists():
        raise FileNotFoundError(f"Source file does not exist: {source_path}")
    if not source_path.is_file():
        raise ValueError(f"Source path is not a file: {source_path}")
    if source_path.suffix.lower() != ".gz":
        raise ValueError(f"Source file must be a .gz file: {source_path}")

    try:
        count = int(argv[2])
    except ValueError as error:
        raise ValueError(f"N must be an integer, got: {argv[2]!r}") from error

    if count < 0:
        raise ValueError("N must be >= 0")

    return source_path, count, output_path


def main(argv: list[str]) -> int:
    """Run the CLI entrypoint and return an exit code."""
    try:
        source_path, count, output_path = parse_args(argv)
        written = extract_first_elements(source_path, count, output_path)
    except Exception as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1

    print(f"Wrote {written} element(s) to {output_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
