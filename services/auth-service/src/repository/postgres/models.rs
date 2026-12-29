use crate::domain::user::{User, UserRole};
use crate::domain::value_objects::email::Email;
use crate::domain::value_objects::name::{FirstName, LastName};
use crate::domain::value_objects::password_hash::PasswordHash;
use crate::repository::errors::RepositoryError;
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
        let password_hash = PasswordHash::try_from(value.password_hash)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let email = Email::try_from(value.email)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let first_name = FirstName::try_from(value.first_name)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        let last_name = LastName::try_from(value.last_name)
            .map_err(|err| RepositoryError::InvalidData(Box::new(err)))?;

        Ok(Self::restore(
            value.id,
            email,
            password_hash,
            first_name,
            last_name,
            value.role.into(),
            value.created_at,
        ))
    }
}
