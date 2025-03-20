#![forbid(unsafe_code)]
#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]

mod errors;
mod migrate;
mod step;

pub use errors::MigrationError;
pub use migrate::Migration;

/// Alias for compatibility with `sqlx`
pub type Migrator = Migration;
