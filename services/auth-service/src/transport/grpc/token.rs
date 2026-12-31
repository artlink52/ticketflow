use crate::domain::token_pair::TokenPair;
use crate::domain::value_objects::refresh_token::RefreshToken;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use proto::auth::v1::TokenPair as ProtoTokenPair;
use std::time::SystemTime;
use tonic::Status;

const ENCODED_REFRESH_TOKEN_LEN: usize = 43;
pub(super) fn encode_refresh_token(token: &RefreshToken) -> String {
    URL_SAFE_NO_PAD.encode(token.expose())
}

pub(super) fn decode_refresh_token(value: &str) -> Result<RefreshToken, Status> {
    if value.len() != ENCODED_REFRESH_TOKEN_LEN {
        return Err(Status::unauthenticated("invalid refresh token"));
    }

    let mut bytes = [0u8; 32];

    let decoded_len = URL_SAFE_NO_PAD
        .decode_slice(value, &mut bytes)
        .map_err(|_| Status::unauthenticated("invalid refresh token"))?;

    if decoded_len != 32 {
        return Err(Status::unauthenticated("invalid refresh token"));
    }

    Ok(RefreshToken::from_bytes(bytes))
}

impl From<TokenPair> for ProtoTokenPair {
    fn from(pair: TokenPair) -> Self {
        let access = pair.access_token();

        Self {
            access_token: access.expose().to_owned(),

            refresh_token: encode_refresh_token(pair.refresh_token()),

            access_expires_at: Some(SystemTime::from(access.expires_at()).into()),

            refresh_expires_at: Some(SystemTime::from(pair.refresh_expires_at()).into()),
        }
    }
}
