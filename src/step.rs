pub enum MigrateStep {
    Up,
    Down,
    Basic,
}

impl MigrateStep {
    pub fn from_filename(filename: &str) -> Self {
        if filename.ends_with(MigrateStep::Up.extension()) {
            Self::Up
        } else if filename.ends_with(MigrateStep::Down.extension()) {
            Self::Down
        } else {
            Self::Basic
        }
    }

    pub fn extension(&self) -> &str {
        match self {
            Self::Up => ".up.sql",
            Self::Down => ".down.sql",
            Self::Basic => ".sql",
        }
    }

    pub fn is_down_migration(&self) -> bool {
        matches!(self, Self::Down)
    }
}
