use jsonwebtoken::errors::{Error as JwtError, ErrorKind};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TokenVerifyError {
    #[error("access token expired")]
    Expired(#[source] JwtError),

    #[error("invalid access token")]
    Invalid(#[source] JwtError),
}

impl From<JwtError> for TokenVerifyError {
    fn from(err: JwtError) -> Self {
        match err.kind() {
           ErrorKind::ExpiredSignature => Self::Expired(err),
           _ => Self::Invalid(err)
        }
    }
}
