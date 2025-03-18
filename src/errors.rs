#[derive(Debug)]
pub enum MigrationError {
    Io(std::io::Error),
    Database(tokio_postgres::Error),
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::Io(err) => std::fmt::Display::fmt(err, f),
            MigrationError::Database(err) => std::fmt::Display::fmt(err, f),
        }
    }
}

impl From<std::io::Error> for MigrationError {
    fn from(kind: std::io::Error) -> Self {
        MigrationError::Io(kind)
    }
}

impl From<tokio_postgres::Error> for MigrationError {
    fn from(kind: tokio_postgres::Error) -> Self {
        MigrationError::Database(kind)
    }
}
