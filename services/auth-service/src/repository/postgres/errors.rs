use crate::repository::errors::RepositoryError;

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        match &error {
            sqlx::Error::Database(db)
                if db.is_unique_violation()
                    && db.constraint() == Some("users_email_unique_idx") =>
            {
                Self::EmailAlreadyExists(Box::new(error))
            }
            sqlx::Error::PoolTimedOut => Self::PoolTimeout(Box::new(error)),
            sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
                Self::DatabaseUnavailable(Box::new(error))
            }
            sqlx::Error::Database(db) if db.code().is_some_and(|code| is_unavailable(&code)) => {
                Self::DatabaseUnavailable(Box::new(error))
            }
            _ => Self::Unexpected(Box::new(error)),
        }
    }
}

fn is_unavailable(sqlstate: &str) -> bool {
    // Connection exceptions, too many connections, server shutdown or startup.
    sqlstate.starts_with("08") || matches!(sqlstate, "53300" | "57P01" | "57P02" | "57P03")
}
