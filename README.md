# Spansh Ingester

Rust program to ingest Elite: Dangerous galaxy data from Spansh and insert it into a PostgreSQL database.

## Structure

- `src/`: Source code for the ingester.
- `src/dao/`: Data access objects for interacting with the database.
- `src/model/`: Logical model of Spansh's data and deserialization logic.
- `utilities/`: Python utility scripts to aid in debugging and exploring dumps.

## Important files

- `galaxy.schema.json`: JSON schema for the galaxy data dumps.
- `postgresql_schema.sql`: SQL schema for the PostgreSQL database.

## Important considerations

The JSON data input is massive (more than 100GB). Therefore, every scripts and programs that interact with JSON data
should be careful to stream each item of the JSON array within the input file instead of loading the entire file into
memory. This is especially important for the Python utilities, which are not designed to handle large data sets in
memory. The Rust ingester is designed to handle streaming data efficiently, but it is still important to be mindful of
memory usage when processing large files.

## CLI modes

- Ingestion mode:
  - `cargo run -- [DUMP_PATH]`
  - `cargo run -- ingest [DUMP_PATH]`
- Fragmentation mode:
  - `cargo run -- fragment <DUMP_PATH> <ITEMS_PER_FRAGMENT>`
  - `cargo run -- fragment --dump-path <DUMP_PATH> <ITEMS_PER_FRAGMENT>`

Fragmentation mode splits a gzip-compressed JSON file containing a top-level array into
`items_<start>_to_<end>.json.gz` files inside a recreated `fragments/` directory next to
the source file. It operates on raw JSON element bytes and does not deserialize elements into
the Rust domain model.

## Deviation from the official Spansh schema

The `body_parent_type` has an additional value of 'Ring', as it appears in the Spansh dumps even though it is not listed
in its schema. Furthermore, `Luminosity` and `SpectralClass` are simplified to Strings instead of enums, as the Spansh
dumps contain a wide variety of values for these fields that do not conform to it's declared strict set of enums. 
This allows for more flexibility in handling the data without losing any information.