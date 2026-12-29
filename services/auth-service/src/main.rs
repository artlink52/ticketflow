use crate::app::App;
use crate::config::AppConfig;
use anyhow::Context;
use common::init_tracing;

mod app;
mod config;
pub mod domain;
pub mod infrastructure;
pub mod repository;
pub mod service;
pub mod transport;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::load()?;

    init_tracing(config.logging.level).context("failed to initialize tracing")?;

    App::build(config).await?.run().await?;

    Ok(())
}
