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