use crate::service::errors::AuthError;
use crate::service::{AuthResult, RegisterCommand};

#[async_trait::async_trait]
pub(crate) trait AuthUseCase: Send + Sync {
    async fn register(&self, command: RegisterCommand) -> Result<AuthResult, AuthError>;
}
