use anyhow::Context;
use config::{Config, File, FileFormat};
use serde::{Deserialize, Deserializer};
use std::net::SocketAddr;
use std::num::NonZeroUsize;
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
pub(crate) struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub password_hashing: PasswordHashingConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub(crate) fn load() -> anyhow::Result<Self> {
        let database_url = dotenvy::var("DATABASE_URL").context("DATABASE_URL must be set")?;

        anyhow::ensure!(
            !database_url.trim().is_empty(),
            "DATABASE_URL must not be empty"
        );

        let defaults = File::from_str(include_str!("../config/default.toml"), FileFormat::Toml);

        Config::builder()
            .add_source(defaults)
            .set_override("database.url", database_url)?
            .build()
            .context("failed to build config")?
            .try_deserialize::<Self>()
            .context("failed to deserialize config")
    }
}

fn deserialize_level<'de, D>(deserializer: D) -> Result<Level, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;

    raw.parse::<Level>().map_err(serde::de::Error::custom)
}
