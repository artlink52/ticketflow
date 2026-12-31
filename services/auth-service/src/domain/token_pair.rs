use crate::domain::value_objects::access_token::AccessToken;
use crate::domain::value_objects::refresh_token::RefreshToken;
use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct TokenPair {
    access_token: AccessToken,
    refresh_token: RefreshToken,
    refresh_expires_at: DateTime<Utc>,
}

impl TokenPair {
    pub(crate) fn new(
        access_token: AccessToken,
        refresh_token: RefreshToken,
        refresh_expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            access_token,
            refresh_token,
            refresh_expires_at,
        }
    }

    pub(crate) fn access_token(&self) -> &AccessToken {
        &self.access_token
    }

    pub(crate) fn refresh_token(&self) -> &RefreshToken {
        &self.refresh_token
    }

    pub(crate) fn refresh_expires_at(&self) -> DateTime<Utc> {
        self.refresh_expires_at
    }
}
