use crate::domain::value_objects::email::Email;
use crate::domain::value_objects::name::{FirstName, LastName};
use crate::domain::value_objects::password_hash::PasswordHash;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserRole {
    Customer,
    Organizer,
    Admin,
}
#[derive(Debug, Eq, PartialEq)]
pub struct User {
    id: Uuid,
    email: Email,
    password_hash: PasswordHash,
    first_name: FirstName,
    last_name: LastName,
    role: UserRole,
    created_at: DateTime<Utc>,
}

impl User {
    pub(crate) fn restore(
        id: Uuid,
        email: Email,
        password_hash: PasswordHash,
        first_name: FirstName,
        last_name: LastName,
        role: UserRole,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            email,
            password_hash,
            first_name,
            last_name,
            role,
            created_at,
        }
    }

    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn email(&self) -> &Email {
        &self.email
    }

    pub(crate) fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub(crate) fn first_name(&self) -> &FirstName {
        &self.first_name
    }

    pub(crate) fn last_name(&self) -> &LastName {
        &self.last_name
    }

    pub(crate) fn role(&self) -> &UserRole {
        &self.role
    }
}

pub struct NewUser {
    id: Uuid,
    email: Email,
    password_hash: PasswordHash,
    first_name: FirstName,
    last_name: LastName,
    role: UserRole,
}

impl NewUser {
    pub(crate) fn new(
        email: Email,
        password_hash: PasswordHash,
        first_name: FirstName,
        last_name: LastName,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            email,
            password_hash,
            first_name,
            last_name,
            role: UserRole::Customer,
        }
    }

    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn email(&self) -> &Email {
        &self.email
    }

    pub(crate) fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub(crate) fn first_name(&self) -> &FirstName {
        &self.first_name
    }

    pub(crate) fn last_name(&self) -> &LastName {
        &self.last_name
    }

    pub(crate) fn role(&self) -> &UserRole {
        &self.role
    }
}
