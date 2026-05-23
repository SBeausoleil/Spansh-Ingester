#![allow(dead_code)]

//! Data models for the Spansh Elite: Dangerous galaxy dump.

/// Exact numeric type used for values that map to PostgreSQL `numeric` columns.
pub type Numeric = rust_decimal::Decimal;

pub mod body;
pub mod db;
pub mod enums;
pub mod faction;
pub mod projection;
pub mod station;
pub mod system;

#[cfg(test)]
mod tests;

