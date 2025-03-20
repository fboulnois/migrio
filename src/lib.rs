#![forbid(unsafe_code)]

mod errors;
mod migrate;
mod step;

pub use errors::MigrationError;
pub use migrate::Migration;

/// Alias for compatibility with `sqlx`
pub type Migrator = Migration;
