use crate::domain::session::{NewRefreshSession, RefreshSession};
use crate::domain::session_policy::SessionPolicy;
use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use crate::repository::postgres::models::RefreshSessionRow;
use crate::service::errors::RepositoryError;
use crate::service::ports::outbound::RefreshSessionRepository;
use sqlx::{Executor, PgPool, Postgres};

pub struct PgRefreshSessionRepository {
    pool: PgPool,
}

impl PgRefreshSessionRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl RefreshSessionRepository for PgRefreshSessionRepository {
    async fn create(
        &self,
        session: &NewRefreshSession,
        policy: &SessionPolicy,
    ) -> Result<RefreshSession, RepositoryError> {
        insert_session(&self.pool, session, policy).await
    }

    async fn rotate(
        &self,
        current_hash: &RefreshTokenHash,
        new_hash: &RefreshTokenHash,
        policy: &SessionPolicy,
    ) -> Result<Option<RefreshSession>, RepositoryError> {
        let row = sqlx::query_as::<_, RefreshSessionRow>(
            r#"
            UPDATE refresh_sessions
            SET
                token_hash = $2,
                expires_at = LEAST(
                    now() + $3,
                    absolute_expires_at
                )
            WHERE token_hash = $1
                AND token_hash <> $2
                AND revoked_at IS NULL
                AND expires_at > now()
                AND absolute_expires_at > now()
            RETURNING *
            "#,
        )
        .bind(current_hash.as_bytes().as_slice())
        .bind(new_hash.as_bytes().as_slice())
        .bind(policy.refresh_ttl())
        .fetch_optional(&self.pool)
        .await?;

        row.map(RefreshSession::try_from).transpose()
    }

    async fn revoke(&self, token_hash: &RefreshTokenHash) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            r#"
                UPDATE refresh_sessions
                SET revoked_at = now()
                WHERE token_hash = $1
                    AND revoked_at IS NULL
            "#,
        )
        .bind(token_hash.as_bytes().as_slice())
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }
}

pub(super) async fn insert_session<'e, E>(
    executor: E,
    session: &NewRefreshSession,
    policy: &SessionPolicy,
) -> Result<RefreshSession, RepositoryError>
where
    E: Executor<'e, Database = Postgres>,
{
    let row = sqlx::query_as::<_, RefreshSessionRow>(
        r#"
            INSERT INTO refresh_sessions (
                id,
                user_id,
                token_hash,
                expires_at,
                absolute_expires_at
            )
            VALUES (
                $1,
                $2,
                $3,
                now() + $4,
                now() + $5
            )
            RETURNING *
            "#,
    )
    .bind(session.id().into_uuid())
    .bind(session.user_id().into_uuid())
    .bind(session.token_hash().as_bytes().as_slice())
    .bind(policy.refresh_ttl())
    .bind(policy.absolute_ttl())
    .fetch_one(executor)
    .await?;

    row.try_into()
}
