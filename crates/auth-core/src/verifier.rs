use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use crate::{AccessTokenClaims, TokenVerifyError};

pub struct JwtTokenVerifier {
    decoding_key: DecodingKey,
    validation: Validation
}

impl JwtTokenVerifier {
    pub fn new(
        decoding_key: DecodingKey,
        issuer: &str,
        audience: &str,
    ) -> Self {
        let mut validation = Validation::new(Algorithm::RS256);

        validation.set_issuer(&[issuer]);
        validation.set_audience(&[audience]);
        validation.set_required_spec_claims(&[
            "exp", "iss", "aud", "sub"
        ]);

        validation.leeway = 0;
        validation.reject_tokens_expiring_in_less_than = 1;

        Self {
            decoding_key,
            validation
        }
    }

    pub fn verify(
        &self,
        token: &str
    ) -> Result<AccessTokenClaims, TokenVerifyError> {
        let token_data = decode::<AccessTokenClaims>(
            token,
            &self.decoding_key,
            &self.validation
        )?;

        Ok(token_data.claims)
    }
}
