# spansh_ingester (Rust)

Rust data model definitions for the Spansh Elite: Dangerous galaxy JSON dump.

## Included model modules

- `src/model/system.rs`: top-level `GalaxySystem` and related system-only types
- `src/model/body.rs`: body, ring, belt, and signal structures
- `src/model/station.rs`: station, market, shipyard, and outfitting structures
- `src/model/faction.rs`: faction and faction-state structures
- `src/model/enums.rs`: shared constrained enum values from schema/DB definitions

## Scope

This project currently includes data structures only.
No parsing, database writes, or transformation logic is implemented.

## Quick check

```bash
cargo check
```

