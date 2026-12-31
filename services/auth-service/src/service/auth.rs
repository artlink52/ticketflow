use crate::domain::token_pair::TokenPair;
use crate::domain::user::NewUser;
use crate::service::commands::RegisterCommand;
use crate::service::errors::AuthError;
use crate::service::ports::outbound::{PasswordHasher, RegistrationRepository, UserRepository};
use crate::service::{AuthUseCase, SessionService};
use auth_core::UserId;
use std::sync::Arc;

pub struct AuthService {
    user_repository: Arc<dyn UserRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    registration_repository: Arc<dyn RegistrationRepository>,
    session_service: SessionService,
}

pub(crate) struct AuthResult {
    pub(crate) user_id: UserId,
    pub(crate) tokens: TokenPair,
}

impl AuthService {
    pub(crate) fn new(
        user_repository: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        registration_repository: Arc<dyn RegistrationRepository>,
        session_service: SessionService,
    ) -> Self {
        Self {
            user_repository,
            password_hasher,
            registration_repository,
            session_service,
        }
    }
}

#[async_trait::async_trait]
impl AuthUseCase for AuthService {
    async fn register(&self, command: RegisterCommand) -> Result<AuthResult, AuthError> {
        let (email, password, first_name, last_name) = command.into_parts();

        let password_hash = self.password_hasher.hash(password).await?;

        let user = NewUser::new(email, password_hash, first_name, last_name);

        let prepared_session = self
            .session_service
            .prepare_session(user.id(), *user.role())
            .await?;

        let saved_session = self
            .registration_repository
            .create_user_with_session(
                &user,
                prepared_session.session(),
                self.session_service.session_policy(),
            )
            .await?;

        let tokens = prepared_session.into_token_pair(saved_session.expires_at());

        Ok(AuthResult {
            user_id: user.id(),
            tokens,
        })
    }
}
