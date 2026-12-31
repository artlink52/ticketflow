use crate::domain::value_objects::refresh_token::RefreshToken;
use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use crate::service::errors::RefreshTokenError;

pub trait RefreshTokenProvider: Send + Sync {
    fn generate(&self) -> Result<RefreshToken, RefreshTokenError>;
    fn hash(&self, token: &RefreshToken) -> RefreshTokenHash;
}
