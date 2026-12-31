use crate::domain::session::{NewRefreshSession, RefreshSession};
use crate::domain::session_policy::SessionPolicy;
use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use crate::service::errors::RepositoryError;

#[async_trait::async_trait]
pub trait RefreshSessionRepository: Send + Sync {
    async fn create(
        &self,
        session: &NewRefreshSession,
        policy: &SessionPolicy,
    ) -> Result<RefreshSession, RepositoryError>;

    async fn rotate(
        &self,
        current_hash: &RefreshTokenHash,
        new_hash: &RefreshTokenHash,
        policy: &SessionPolicy,
    ) -> Result<Option<RefreshSession>, RepositoryError>;

    async fn revoke(&self, token_hash: &RefreshTokenHash) -> Result<bool, RepositoryError>;
}
