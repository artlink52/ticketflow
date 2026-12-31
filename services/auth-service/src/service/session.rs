use crate::domain::session::NewRefreshSession;
use crate::domain::session_policy::SessionPolicy;
use crate::domain::token_pair::TokenPair;
use crate::domain::value_objects::access_token::AccessToken;
use crate::domain::value_objects::refresh_token::RefreshToken;
use crate::service::errors::AuthError;
use crate::service::ports::outbound::{
    RefreshSessionRepository, RefreshTokenProvider, TokenIssuer,
};
use auth_core::{UserId, UserRole};
use chrono::{DateTime, Utc};
use std::sync::Arc;

pub(crate) struct SessionService {
    session_repository: Arc<dyn RefreshSessionRepository>,
    refresh_token_provider: Arc<dyn RefreshTokenProvider>,
    token_issuer: Arc<dyn TokenIssuer>,
    session_policy: SessionPolicy,
}

pub(super) struct PreparedSession {
    session: NewRefreshSession,
    access_token: AccessToken,
    refresh_token: RefreshToken,
}

impl PreparedSession {
    pub(super) fn session(&self) -> &NewRefreshSession {
        &self.session
    }

    pub(super) fn into_token_pair(self, refresh_expires_at: DateTime<Utc>) -> TokenPair {
        TokenPair::new(self.access_token, self.refresh_token, refresh_expires_at)
    }
}

impl SessionService {
    pub(crate) fn new(
        session_repository: Arc<dyn RefreshSessionRepository>,
        refresh_token_provider: Arc<dyn RefreshTokenProvider>,
        token_issuer: Arc<dyn TokenIssuer>,
        session_policy: SessionPolicy,
    ) -> Self {
        Self {
            session_repository,
            refresh_token_provider,
            token_issuer,
            session_policy,
        }
    }

    pub(super) fn session_policy(&self) -> &SessionPolicy {
        &self.session_policy
    }

    pub(super) async fn logout(&self, refresh_token: &RefreshToken) -> Result<(), AuthError> {
        let refresh_token_hash = self.refresh_token_provider.hash(refresh_token);

        self.session_repository.revoke(&refresh_token_hash).await?;

        Ok(())
    }

    pub(super) async fn create_session(
        &self,
        user_id: UserId,
        user_role: UserRole,
    ) -> Result<TokenPair, AuthError> {
        let prepared = self.prepare_session(user_id, user_role).await?;

        let saved_session = self
            .session_repository
            .create(prepared.session(), &self.session_policy)
            .await?;

        Ok(prepared.into_token_pair(saved_session.expires_at()))
    }

    pub(super) async fn prepare_session(
        &self,
        user_id: UserId,
        user_role: UserRole,
    ) -> Result<PreparedSession, AuthError> {
        let refresh_token = self.refresh_token_provider.generate()?;

        let refresh_token_hash = self.refresh_token_provider.hash(&refresh_token);

        let new_session = NewRefreshSession::new(user_id, refresh_token_hash);

        let access_token = self
            .token_issuer
            .issue_access_token(user_id, user_role, new_session.id())
            .await?;

        Ok(PreparedSession {
            session: new_session,
            access_token,
            refresh_token,
        })
    }
}
