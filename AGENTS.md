# AGENTS Guide

## Project mission and data flow
- Ingest massive Spansh galaxy dumps (`.json.gz`) into PostgreSQL `elite` schema with streaming, not full-file loading.
- Runtime flow is: `src/main.rs` -> `src/parser.rs` (`GalaxyDumpStreamReader::next_system`) -> `src/filter.rs` -> `src/dao/system_dao.rs`.
- `SystemDao::insert` projects one `StarSystem` into relational rows (`src/dao/projection.rs`) and writes all tables in one DB transaction.
- The relational contract is defined in `postgresql_schema.sql`; projection row structs in `src/dao/db.rs` mirror these tables.

## Core architecture boundaries
- `src/model/*`: serde-facing domain model for Spansh JSON; business invariants are enforced here.
- `src/parser.rs`: streaming JSON object extraction from gzip, supports both top-level array and NDJSON-like object streams.
- `src/dao/projection.rs`: pure model->row projection, including synthetic key counters for `bigserial`-like child rows.
- `src/dao/system_dao.rs`: SQL upsert layer only; no schema derivation logic should live here.

## Critical invariants (easy to break)
- `StarSystem` faction normalization is mandatory: referenced controlling factions must exist in `system.factions` for FK safety (`src/model/system.rs`, `ensure_all_factions_present`).
- Station ingestion is intentionally lenient in vectors: invalid stations are dropped by `deserialize_opt_station_vec` (`src/model/station.rs`) instead of failing entire system.
- Numeric/timestamp fields intentionally use exact or controlled conversions (`Decimal`, custom timestamp deserializers in `src/model/mod.rs`).
- `Projector` counters must remain monotonic across `take_rows()` calls; this preserves synthetic FK consistency in streaming mode (`src/dao/projection.rs`).

## Database and type conventions
- Use `EliteId64` (`src/dao/db.rs`) for `elite.u64` domain values; avoid raw signed integers for id64 columns.
- Many write paths upsert on natural keys (`ON CONFLICT`); preserve these conflict targets when modifying SQL in `src/dao/system_dao.rs`.
- App treats all timestamps as UTC but stores `timestamp without time zone` (see `utc_to_primitive` in `src/dao/projection.rs` and schema comments).
- Enum mapping relies on macro-expanded serde/postgres renames (`spansh_ingester_macros/src/lib.rs`, `src/model/enums.rs`).

## Developer workflows
- Build/check core crate:
  - `cargo check`
- Run unit tests only (no DB dependency):
  - `cargo test --lib`
- Run integration tests (requires local PostgreSQL + env vars):
  - `set postgres_elite_user=...`
  - `set postgres_elite_pwd=...`
  - `cargo test --test system_dao_integration_tests`
- Execute ingester binary (expects `~/spansh_data/galaxy.json.gz` from `IngesterConfig::initialize`):
  - `cargo run`

## Observed current test state
- `cargo test --lib` currently fails 2 parser assertions expecting minified JSON substrings; parser now emits formatted payloads in error text (`src/parser.rs` tests `includes_failing_payload_when_system_shape_is_invalid`, `includes_only_failing_element_payload_for_array_input`).

## Change guidance for agents
- Prefer changing projection/model logic before SQL when adding new fields; SQL should mostly reflect already-projected row data.
- When adding station/faction behavior, update both normalization tests in `src/model/tests.rs` and DAO integration coverage in `tests/system_dao_integration_tests.rs`.
- Keep memory behavior streaming-friendly; avoid introducing full-dump materialization in parser/ingestion paths.
- If adding enum values, update both `postgresql_schema.sql` and corresponding Rust enums/rename attributes together.

