use crate::domain::value_objects::refresh_token::RefreshToken;
use crate::domain::value_objects::refresh_token_hash::RefreshTokenHash;
use crate::service::errors::RefreshTokenError;
use crate::service::ports::outbound::RefreshTokenProvider;
use sha2::{Digest, Sha256};

pub struct SecureRefreshTokenProvider;

impl RefreshTokenProvider for SecureRefreshTokenProvider {
    fn generate(&self) -> Result<RefreshToken, RefreshTokenError> {
        let mut bytes = [0u8; 32];

        getrandom::fill(&mut bytes)
            .map_err(|err| RefreshTokenError::GenerationFailed(Box::new(err)))?;

        Ok(RefreshToken::from_bytes(bytes))
    }

    fn hash(&self, token: &RefreshToken) -> RefreshTokenHash {
        let hash = Sha256::digest(token.expose());

        RefreshTokenHash::from_bytes(hash.into())
    }
}
