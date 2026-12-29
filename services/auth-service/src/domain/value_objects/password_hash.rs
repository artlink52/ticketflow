use crate::domain::errors::InvalidPasswordHash;
use std::fmt::{Debug, Formatter};

#[derive(PartialEq, Eq)]
pub struct PasswordHash(String);

impl Debug for PasswordHash {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("PasswordHash([REDACTED])")
    }
}

impl PasswordHash {
    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for PasswordHash {
    type Error = InvalidPasswordHash;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let parsed = password_hash::PasswordHash::new(&value)?;

        if parsed.salt.is_none() || parsed.hash.is_none() {
            return Err(InvalidPasswordHash::Incomplete);
        }

        Ok(Self(value))
    }
}
