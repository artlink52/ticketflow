use crate::domain::value_objects::access_token::AccessToken;
use crate::service::errors::TokenIssueError;
use crate::service::ports::outbound::TokenIssuer;
use anyhow::Context;
use auth_core::{AccessTokenClaims, SessionId, UserId, UserRole};
use chrono::{DateTime, Utc};
use common::BlockingExecutor;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

pub struct JwtTokenIssuer {
    encoding_key: Arc<EncodingKey>,
    issuer: String,
    audience: String,
    access_token_ttl_secs: NonZeroU64,
    executor: BlockingExecutor,
}

impl JwtTokenIssuer {
    pub fn new(
        encoding_key: EncodingKey,
        issuer: String,
        audience: String,
        access_token_ttl_secs: NonZeroU64,
        executor: BlockingExecutor,
    ) -> Self {
        Self {
            encoding_key: Arc::new(encoding_key),
            issuer,
            audience,
            access_token_ttl_secs,
            executor,
        }
    }
}

#[async_trait::async_trait]
impl TokenIssuer for JwtTokenIssuer {
    async fn issue_access_token(
        &self,
        user_id: UserId,
        role: UserRole,
        session_id: SessionId,
    ) -> Result<AccessToken, TokenIssueError> {
        let encoding_key = Arc::clone(&self.encoding_key);
        let issuer = self.issuer.clone();
        let audience = self.audience.clone();
        let ttl = self.access_token_ttl_secs;

        self.executor
            .execute(move || {
                let issued_at = Utc::now().timestamp();

                let ttl_secs =
                    i64::try_from(ttl.get()).map_err(|_| TokenIssueError::InvalidExpiration)?;
                let expires_at = issued_at
                    .checked_add(ttl_secs)
                    .ok_or(TokenIssueError::InvalidExpiration)?;

                let expires_at_datetime = DateTime::<Utc>::from_timestamp(expires_at, 0)
                    .ok_or(TokenIssueError::InvalidExpiration)?;

                let claims = AccessTokenClaims {
                    user_id,
                    session_id,
                    token_id: Uuid::new_v4(),
                    role,
                    issuer,
                    audience,
                    issued_at,
                    expires_at,
                };

                let header = Header::new(Algorithm::RS256);

                let token = encode(&header, &claims, encoding_key.as_ref())
                    .map_err(|err| TokenIssueError::SigningFailed(Box::new(err)))?;

                Ok(AccessToken::new(token, expires_at_datetime))
            })
            .await
            .map_err(|err| TokenIssueError::TaskFailed(Box::new(err)))?
    }
}

pub(crate) async fn load_encoding_key(path: &Path) -> anyhow::Result<EncodingKey> {
    let pem = tokio::fs::read(path)
        .await
        .context("failed to read pem file")?;

    let encoding_key = EncodingKey::from_rsa_pem(&pem).context("failed to get encoding key")?;

    Ok(encoding_key)
}
