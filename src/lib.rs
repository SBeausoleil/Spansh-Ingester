//! Spansh Galaxy Dump Ingester Library
//!
//! This library provides data models and database access objects for Elite: Dangerous
//! galaxy data from the Spansh dump.

// Re-export public modules for use by integration tests and external consumers
pub mod model;
pub mod dao;
pub mod fragmenter;
pub mod ingester_conf;
pub mod parser;
pub mod checkpoint;

