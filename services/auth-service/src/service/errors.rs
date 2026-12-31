use crate::domain::errors::{EmailError, NameError, PasswordError};
use common::BoxError;
use thiserror::Error;

mod repository;
pub(crate) use repository::RepositoryError;

#[derive(Error, Debug)]
pub enum ValidationError {
    #[error("invalid email")]
    InvalidEmail(#[source] EmailError),

    #[error("invalid password")]
    InvalidPassword(#[source] PasswordError),

    #[error("invalid first_name")]
    InvalidFirstName(#[source] NameError),

    #[error("invalid last_name")]
    InvalidLastName(#[source] NameError),
}

#[derive(Debug, Error)]
#[error("validation failed")]
pub struct ValidationErrors {
    first: ValidationError,
    rest: Vec<ValidationError>,
}

impl ValidationErrors {
    pub(super) fn from_errors(errors: impl IntoIterator<Item = ValidationError>) -> Option<Self> {
        let mut iter = errors.into_iter();

        Some(Self {
            first: iter.next()?,
            rest: iter.collect(),
        })
    }
}

impl IntoIterator for ValidationErrors {
    type Item = ValidationError;
    type IntoIter =
        std::iter::Chain<std::iter::Once<ValidationError>, std::vec::IntoIter<ValidationError>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(self.first).chain(self.rest)
    }
}

#[derive(Error)]
pub enum PasswordHashError {
    #[error("hashing failed")]
    HashingFailed(#[source] BoxError),

    #[error("Invalid hash")]
    InvalidHash(#[source] BoxError),

    #[error("verification failed")]
    VerificationFailed(#[source] BoxError),

    #[error("task failed")]
    TaskFailed(#[source] BoxError),
}

impl std::fmt::Debug for PasswordHashError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("email already exists")]
    EmailAlreadyExists(#[source] RepositoryError),

    #[error("service unavailable")]
    ServiceUnavailable(#[source] RepositoryError),

    #[error("password hashing failed")]
    HashingFailed(#[from] PasswordHashError),

    #[error("token issuance failed")]
    TokenIssueFailed(#[from] TokenIssueError),

    #[error("generate refresh token failed")]
    RefreshTokenFailed(#[from] RefreshTokenError),

    #[error("internal error")]
    Internal(#[source] RepositoryError),
}

impl From<RepositoryError> for AuthError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::EmailAlreadyExists(_) => Self::EmailAlreadyExists(err),
            RepositoryError::DatabaseUnavailable(_) | RepositoryError::PoolTimeout(_) => {
                Self::ServiceUnavailable(err)
            }
            RepositoryError::InvalidData(_)
            | RepositoryError::Unexpected(_)
            | RepositoryError::SessionUserMismatch => Self::Internal(err),
        }
    }
}

#[derive(Error)]
pub enum TokenIssueError {
    #[error("failed to sign access token")]
    SigningFailed(#[source] BoxError),

    #[error("token issuance task failed")]
    TaskFailed(#[source] BoxError),

    #[error("invalid access token expiration")]
    InvalidExpiration,
}

impl std::fmt::Debug for TokenIssueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

#[derive(Debug, Error)]
pub enum RefreshTokenError {
    #[error("failed to generate refresh token")]
    GenerationFailed(#[source] BoxError),
}
