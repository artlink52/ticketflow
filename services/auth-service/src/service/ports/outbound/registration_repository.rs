use crate::domain::session::{NewRefreshSession, RefreshSession};
use crate::domain::session_policy::SessionPolicy;
use crate::domain::user::NewUser;
use crate::service::errors::RepositoryError;

#[async_trait::async_trait]
pub trait RegistrationRepository: Send + Sync {
    async fn create_user_with_session(
        &self,
        user: &NewUser,
        session: &NewRefreshSession,
        policy: &SessionPolicy,
    ) -> Result<RefreshSession, RepositoryError>;
}
