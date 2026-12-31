use common::BoxError;
use std::fmt;

#[derive(thiserror::Error)]
pub enum RepositoryError {
    #[error("email is already registered")]
    EmailAlreadyExists(#[source] BoxError),

    #[error("database is unavailable")]
    DatabaseUnavailable(#[source] BoxError),

    #[error("timed out waiting for a database connection")]
    PoolTimeout(#[source] BoxError),

    #[error("invalid data retrieved from database")]
    InvalidData(#[source] BoxError),

    #[error("initial session belongs to a different user")]
    SessionUserMismatch,

    #[error("unexpected repository error")]
    Unexpected(#[source] BoxError),
}

// Driver diagnostics may contain row values. Inspect the cause explicitly via Error::source().
impl fmt::Debug for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
