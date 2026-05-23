#!/usr/bin/env python3
import json
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print(f"Usage: {Path(sys.argv[0]).name} <json_file>")
        return 1

    json_path = Path(sys.argv[1])

    try:
        with json_path.open("r", encoding="utf-8") as f:
            data = json.load(f)
    except FileNotFoundError:
        print(f"Error: file not found: {json_path}")
        return 1
    except json.JSONDecodeError as e:
        print(f"Error: invalid JSON ({e})")
        return 1

    if not isinstance(data, list):
        print("Error: top-level JSON value is not an array")
        return 1

    print(len(data))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())