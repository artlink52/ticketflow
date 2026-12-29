use crate::domain::value_objects::password::Password;
use crate::domain::value_objects::password_hash::PasswordHash;
use crate::service::errors::PasswordHashError;
use crate::service::ports::password_hasher::PasswordHasher;
use argon2::Argon2;
use password_hash::rand_core::OsRng;
use password_hash::{
    PasswordHash as PhcPasswordHash, PasswordHasher as _, PasswordVerifier, SaltString,
};
use std::num::NonZeroUsize;
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct Argon2PasswordHasher {
    semaphore: Arc<Semaphore>,
}

impl Argon2PasswordHasher {
    pub fn new(max_concurrent: NonZeroUsize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent.get())),
        }
    }
    async fn run_blocking<F, T>(&self, operation: F) -> Result<T, PasswordHashError>
    where
        F: FnOnce() -> Result<T, PasswordHashError> + Send + 'static,
        T: Send + 'static,
    {
        let permit = Arc::clone(&self.semaphore)
            .acquire_owned()
            .await
            .map_err(|err| PasswordHashError::TaskFailed(Box::new(err)))?;

        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            operation()
        })
        .await
        .map_err(|err| PasswordHashError::TaskFailed(Box::new(err)))?
    }
}

#[async_trait::async_trait]
impl PasswordHasher for Argon2PasswordHasher {
    async fn hash(&self, password: Password) -> Result<PasswordHash, PasswordHashError> {
        self.run_blocking(move || {
            let salt = SaltString::generate(&mut OsRng);

            let phc = Argon2::default()
                .hash_password(password.expose().as_bytes(), &salt)
                .map_err(|err| PasswordHashError::HashingFailed(Box::new(err)))?
                .to_string();

            PasswordHash::try_from(phc).map_err(|err| PasswordHashError::InvalidHash(Box::new(err)))
        })
        .await
    }

    async fn verify(
        &self,
        password: Password,
        password_hash: PasswordHash,
    ) -> Result<bool, PasswordHashError> {
        self.run_blocking(move || {
            let parsed = PhcPasswordHash::new(password_hash.expose())
                .map_err(|err| PasswordHashError::InvalidHash(Box::new(err)))?;

            let verified = Argon2::default().verify_password(password.expose().as_bytes(), &parsed);

            match verified {
                Ok(()) => Ok(true),
                Err(password_hash::Error::Password) => Ok(false),
                Err(err) => Err(PasswordHashError::VerificationFailed(Box::new(err))),
            }
        })
        .await
    }
}
