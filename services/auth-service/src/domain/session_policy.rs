use crate::domain::errors::SessionPolicyError;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionPolicy {
    refresh_ttl: Duration,
    absolute_ttl: Duration,
}

impl SessionPolicy {
    pub(crate) fn try_new(
        refresh_ttl: Duration,
        absolute_ttl: Duration,
    ) -> Result<Self, SessionPolicyError> {
        if refresh_ttl.is_zero() {
            return Err(SessionPolicyError::ZeroRefreshTtl);
        }

        if absolute_ttl.is_zero() {
            return Err(SessionPolicyError::ZeroAbsoluteTtl);
        }

        if absolute_ttl < refresh_ttl {
            return Err(SessionPolicyError::AbsoluteTtlTooShort);
        }

        Ok(Self {
            refresh_ttl,
            absolute_ttl,
        })
    }

    pub(crate) fn refresh_ttl(&self) -> Duration {
        self.refresh_ttl
    }
    pub(crate) fn absolute_ttl(&self) -> Duration {
        self.absolute_ttl
    }
}
