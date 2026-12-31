use crate::domain::value_objects::access_token::AccessToken;
use crate::service::errors::TokenIssueError;
use auth_core::{SessionId, UserId, UserRole};

#[async_trait::async_trait]
pub trait TokenIssuer: Send + Sync {
    async fn issue_access_token(
        &self,
        user_id: UserId,
        role: UserRole,
        session_id: SessionId,
    ) -> Result<AccessToken, TokenIssueError>;
}
