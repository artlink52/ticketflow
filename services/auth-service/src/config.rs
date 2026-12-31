use crate::domain::errors::SessionPolicyError;
use crate::domain::session_policy::SessionPolicy;
use anyhow::Context;
use config::{Config, File, FileFormat};
use serde::{Deserialize, Deserializer};
use std::net::SocketAddr;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::PathBuf;
use std::time::Duration;
use tracing::Level;

#[derive(Deserialize)]
pub struct ServerConfig {
    pub address: SocketAddr,
}

#[derive(Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub acquire_timeout_secs: u64,
}

impl DatabaseConfig {
    pub(crate) fn acquire_timeout(&self) -> Duration {
        Duration::from_secs(self.acquire_timeout_secs)
    }
}

#[derive(Deserialize)]
pub struct PasswordHashingConfig {
    pub max_concurrent: NonZeroUsize,
}

#[derive(Deserialize)]
pub struct LoggingConfig {
    #[serde(deserialize_with = "deserialize_level")]
    pub level: Level,
}

#[derive(Deserialize)]
pub struct JwtConfig {
    pub issuer: String,
    pub audience: String,
    pub access_token_ttl_secs: NonZeroU64,
    pub max_concurrent: NonZeroUsize,
    pub private_key_path: PathBuf,
    pub public_key_path: PathBuf,
}

#[derive(Deserialize)]
pub struct SessionConfig {
    pub refresh_token_ttl_secs: NonZeroU64,
    pub absolute_ttl_secs: NonZeroU64,
}

#[derive(Deserialize)]
pub(crate) struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub password_hashing: PasswordHashingConfig,
    pub logging: LoggingConfig,
    pub jwt: JwtConfig,
    pub session: SessionConfig,
}

impl AppConfig {
    pub(crate) fn load() -> anyhow::Result<Self> {
        let database_url = dotenvy::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        anyhow::ensure!(
            !database_url.trim().is_empty(),
            "DATABASE_URL must not be empty"
        );

        let jwt_private =
            dotenvy::var("JWT_PRIVATE_KEY_PATH").context("JWT_PRIVATE_KEY_PATH must be set")?;
        anyhow::ensure!(
            !jwt_private.trim().is_empty(),
            "JWT_PRIVATE_KEY_PATH must not be empty"
        );

        let jwt_public =
            dotenvy::var("JWT_PUBLIC_KEY_PATH").context("JWT_PUBLIC_KEY_PATH must be set")?;
        anyhow::ensure!(
            !jwt_public.trim().is_empty(),
            "JWT_PUBLIC_KEY_PATH must not be empty"
        );

        let defaults = File::from_str(include_str!("../config/default.toml"), FileFormat::Toml);

        let config = Config::builder()
            .add_source(defaults)
            .set_override("database.url", database_url)?
            .set_override("jwt.private_key_path", jwt_private)?
            .set_override("jwt.public_key_path", jwt_public)?
            .build()
            .context("failed to build config")?
            .try_deserialize::<Self>()
            .context("failed to deserialize config")?;

        Ok(config)
    }
}

fn deserialize_level<'de, D>(deserializer: D) -> Result<Level, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;

    raw.parse::<Level>().map_err(serde::de::Error::custom)
}

impl TryFrom<&SessionConfig> for SessionPolicy {
    type Error = SessionPolicyError;

    fn try_from(config: &SessionConfig) -> Result<Self, Self::Error> {
        Self::try_new(
            Duration::from_secs(config.refresh_token_ttl_secs.get()),
            Duration::from_secs(config.absolute_ttl_secs.get()),
        )
    }
}
