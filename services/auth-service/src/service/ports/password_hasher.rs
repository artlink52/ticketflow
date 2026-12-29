use crate::domain::value_objects::password::Password;
use crate::domain::value_objects::password_hash::PasswordHash;
use crate::service::errors::PasswordHashError;

#[async_trait::async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: Password) -> Result<PasswordHash, PasswordHashError>;

    async fn verify(
        &self,
        password: Password,
        password_hash: PasswordHash,
    ) -> Result<bool, PasswordHashError>;
}
