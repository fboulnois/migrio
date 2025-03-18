/// Error handling for migrations
#[derive(Debug)]
pub enum MigrationError {
    /// An I/O operation failed
    Io(std::io::Error),
    /// A database operation failed
    Database(tokio_postgres::Error),
}

/// Convert `MigrationError` to a string
impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::Io(err) => std::fmt::Display::fmt(err, f),
            MigrationError::Database(err) => std::fmt::Display::fmt(err, f),
        }
    }
}

/// Convert `std::io::Error` to `MigrationError`
impl From<std::io::Error> for MigrationError {
    fn from(kind: std::io::Error) -> Self {
        MigrationError::Io(kind)
    }
}

/// Convert `tokio_postgres::Error` to `MigrationError`
impl From<tokio_postgres::Error> for MigrationError {
    fn from(kind: tokio_postgres::Error) -> Self {
        MigrationError::Database(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_error_io() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "io error");
        let error = MigrationError::from(io_error);
        assert_eq!(format!("{error}"), "io error");
    }

    #[test]
    fn test_migration_error_database() {
        let pg_error = tokio_postgres::Error::__private_api_timeout(); // uh oh
        let error = MigrationError::from(pg_error);
        assert_eq!(format!("{error}"), "timeout waiting for server");
    }
}
