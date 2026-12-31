use crate::domain::session::RefreshSession;
use crate::domain::user::User;
use crate::domain::value_objects::email::Email;
use crate::domain::value_objects::name::{FirstName, LastName};
use crate::domain::value_objects::password_hash::PasswordHash;
use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use crate::service::errors::RepositoryError;
use auth_core::{SessionId, UserId, UserRole};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub(super) enum UserRoleRow {
    Customer,
    Organizer,
    Admin,
}

#[derive(sqlx::FromRow)]
pub(super) struct UserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    first_name: String,
    last_name: String,
    role: UserRoleRow,
    created_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
pub(super) struct RefreshSessionRow {
    id: Uuid,
    user_id: Uuid,
    token_hash: Vec<u8>,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    absolute_expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
}

impl From<UserRoleRow> for UserRole {
    fn from(value: UserRoleRow) -> Self {
        match value {
            UserRoleRow::Customer => Self::Customer,
            UserRoleRow::Organizer => Self::Organizer,
            UserRoleRow::Admin => Self::Admin,
        }
    }
}

impl From<&UserRole> for UserRoleRow {
    fn from(value: &UserRole) -> Self {
        match value {
            UserRole::Customer => Self::Customer,
            UserRole::Organizer => Self::Organizer,
            UserRole::Admin => Self::Admin,
        }
    }
}

impl TryFrom<UserRow> for User {
    type Error = RepositoryError;
    fn try_from(value: UserRow) -> Result<Self, Self::Error> {
        let user_id = UserId::from(value.id);

        let password_hash = PasswordHash::try_from(value.password_hash)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let email = Email::try_from(value.email)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let first_name = FirstName::try_from(value.first_name)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let last_name = LastName::try_from(value.last_name)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        Ok(Self::restore(
            user_id,
            email,
            password_hash,
            first_name,
            last_name,
            value.role.into(),
            value.created_at,
        ))
    }
}

impl TryFrom<RefreshSessionRow> for RefreshSession {
    type Error = RepositoryError;
    fn try_from(value: RefreshSessionRow) -> Result<Self, Self::Error> {
        let session_id = SessionId::from(value.id);
        let user_id = UserId::from(value.user_id);

        let bytes: [u8; 32] = value
            .token_hash
            .as_slice()
            .try_into()
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let token_hash = RefreshTokenHash::from_bytes(bytes);

        Ok(Self::restore(
            session_id,
            user_id,
            token_hash,
            value.created_at,
            value.expires_at,
            value.absolute_expires_at,
            value.revoked_at,
        ))
    }
}
