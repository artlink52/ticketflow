use crate::domain::user::NewUser;
use crate::service::commands::RegisterCommand;
use crate::service::errors::AuthError;
use crate::service::ports::password_hasher::PasswordHasher;
use crate::service::ports::user_repository::UserRepository;
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthService {
    user_repository: Arc<dyn UserRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
}

impl AuthService {
    pub(crate) fn new(
        user_repository: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
    ) -> Self {
        Self {
            user_repository,
            password_hasher,
        }
    }

    pub(crate) async fn register(&self, command: RegisterCommand) -> Result<Uuid, AuthError> {
        let (email, password, first_name, last_name) = command.into_parts();

        let password_hash = self.password_hasher.hash(password).await?;

        let user = NewUser::new(email, password_hash, first_name, last_name);

        let saved_user = self.user_repository.create(&user).await?;

        Ok(saved_user.id())
    }
}
