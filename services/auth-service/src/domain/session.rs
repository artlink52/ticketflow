use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use auth_core::{SessionId, UserId};
use chrono::{DateTime, Utc};

pub struct NewRefreshSession {
    id: SessionId,
    user_id: UserId,
    token_hash: RefreshTokenHash,
}

impl NewRefreshSession {
    pub(crate) fn new(user_id: UserId, token_hash: RefreshTokenHash) -> Self {
        Self {
            id: SessionId::generate(),
            user_id,
            token_hash,
        }
    }

    pub(crate) fn id(&self) -> SessionId {
        self.id
    }

    pub(crate) fn user_id(&self) -> UserId {
        self.user_id
    }

    pub(crate) fn token_hash(&self) -> &RefreshTokenHash {
        &self.token_hash
    }
}

pub struct RefreshSession {
    id: SessionId,
    user_id: UserId,
    token_hash: RefreshTokenHash,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    absolute_expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

impl RefreshSession {
    pub(crate) fn restore(
        id: SessionId,
        user_id: UserId,
        token_hash: RefreshTokenHash,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        absolute_expires_at: DateTime<Utc>,
        revoked_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            user_id,
            token_hash,
            created_at,
            expires_at,
            absolute_expires_at,
            revoked_at,
        }
    }

    pub(crate) fn id(&self) -> SessionId {
        self.id
    }

    pub(crate) fn user_id(&self) -> UserId {
        self.user_id
    }

    pub(crate) fn token_hash(&self) -> &RefreshTokenHash {
        &self.token_hash
    }

    pub(crate) fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub(crate) fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    pub(crate) fn absolute_expires_at(&self) -> DateTime<Utc> {
        self.absolute_expires_at
    }

    pub(crate) fn revoked_at(&self) -> Option<DateTime<Utc>> {
        self.revoked_at
    }

    pub(crate) fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    pub(crate) fn is_expired(&self, now: DateTime<Utc>) -> bool {
        now >= self.expires_at || now >= self.absolute_expires_at
    }

    pub(crate) fn is_active(&self, now: DateTime<Utc>) -> bool {
        !self.is_revoked() && !self.is_expired(now)
    }
}
