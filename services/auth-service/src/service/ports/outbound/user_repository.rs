use crate::domain::user::{NewUser, User};
use crate::domain::value_objects::email::Email;
use crate::service::errors::RepositoryError;
use async_trait::async_trait;
use auth_core::UserId;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &NewUser) -> Result<User, RepositoryError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, RepositoryError>;
}
