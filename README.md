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