use crate::domain::session::{NewRefreshSession, RefreshSession};
use crate::domain::session_policy::SessionPolicy;
use crate::domain::user::NewUser;
use crate::repository::postgres::session::insert_session;
use crate::repository::postgres::user::insert_user;
use crate::service::errors::RepositoryError;
use crate::service::ports::outbound::RegistrationRepository;
use sqlx::PgPool;

pub struct PgRegistrationRepository {
    pool: PgPool,
}

impl PgRegistrationRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl RegistrationRepository for PgRegistrationRepository {
    async fn create_user_with_session(
        &self,
        user: &NewUser,
        session: &NewRefreshSession,
        policy: &SessionPolicy,
    ) -> Result<RefreshSession, RepositoryError> {
        if user.id() != session.user_id() {
            return Err(RepositoryError::SessionUserMismatch);
        }

        let mut tx = self.pool.begin().await?;

        insert_user(&mut *tx, user).await?;

        let saved_session = insert_session(&mut *tx, session, policy).await?;

        tx.commit().await?;

        Ok(saved_session)
    }
}
