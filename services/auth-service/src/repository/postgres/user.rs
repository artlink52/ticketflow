use crate::domain::user::{NewUser, User};
use crate::domain::value_objects::email::Email;
use crate::repository::postgres::models::{UserRoleRow, UserRow};
use crate::service::errors::RepositoryError;
use crate::service::ports::outbound::UserRepository;
use async_trait::async_trait;
use auth_core::UserId;
use sqlx::{Executor, PgPool, Postgres};

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn create(&self, user: &NewUser) -> Result<User, RepositoryError> {
        insert_user(&self.pool, user).await
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as::<_, UserRow>(
            r#"
            SELECT id, email,password_hash,  first_name, last_name, role, created_at
            FROM users
            WHERE LOWER(email) = LOWER($1)
            "#,
        )
        .bind(email.as_str())
        .fetch_optional(&self.pool)
        .await?;

        row.map(User::try_from).transpose()
    }

    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query_as::<_, UserRow>(
            r#"
            SELECT id, email, password_hash, first_name, last_name, role, created_at
            FROM users
            WHERE id = $1
            "#,
        )
        .bind(id.into_uuid())
        .fetch_optional(&self.pool)
        .await?;

        row.map(User::try_from).transpose()
    }
}

pub(super) async fn insert_user<'e, E>(executor: E, user: &NewUser) -> Result<User, RepositoryError>
where
    E: Executor<'e, Database = Postgres>,
{
    let row = sqlx::query_as::<_, UserRow>(
        r#"
            INSERT INTO users (
                id, email, password_hash, first_name, last_name, role
            ) VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
    )
    .bind(user.id().into_uuid())
    .bind(user.email().as_str())
    .bind(user.password_hash().expose())
    .bind(user.first_name().as_str())
    .bind(user.last_name().as_str())
    .bind(UserRoleRow::from(user.role()))
    .fetch_one(executor)
    .await?;

    row.try_into()
}
