use std::fmt::Debug;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum EmailError {
    #[error("email cannot be empty")]
    Empty,

    #[error("invalid format of email: {0}")]
    InvalidFormat(#[from] email_address::Error),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PasswordError {
    #[error("password cannot be empty")]
    Empty,

    #[error("password must contain at least {min} characters")]
    TooShort { min: usize },

    #[error("password must contain at most {max} characters")]
    TooLong { max: usize },
}

#[derive(Debug, Error)]
pub enum InvalidPasswordHash {
    #[error("invalid PHC format")]
    Format(#[from] password_hash::Error),

    #[error("missing salt or hash")]
    Incomplete,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum NameError {
    #[error("name cannot be empty")]
    Empty,

    #[error("name must contain at most {max} characters")]
    TooLong { max: usize },

    #[error("name contains invalid characters")]
    InvalidCharacters,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionPolicyError {
    #[error("refresh ttl must be greater than zero")]
    ZeroRefreshTtl,

    #[error("absolute ttl must be greater than zero")]
    ZeroAbsoluteTtl,

    #[error("absolute ttl must be greater than or equal refresh ttl")]
    AbsoluteTtlTooShort,
}
