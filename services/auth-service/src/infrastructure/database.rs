use crate::config::DatabaseConfig;
use anyhow::Context;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub(crate) async fn create_pool(config: &DatabaseConfig) -> anyhow::Result<PgPool> {
    tracing::info!(
        max_connections = config.max_connections,
        acquire_timeout_secs = config.acquire_timeout_secs,
        "Initializing PostgreSQL connection pool"
    );

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .acquire_timeout(config.acquire_timeout())
        .connect(&config.url)
        .await
        .context("failed to connect to postgres")?;

    tracing::info!("PostgreSQL connection pool initialized");

    Ok(pool)
}

pub(crate) async fn run_migrations(pool: &PgPool) -> anyhow::Result<()> {
    tracing::info!("Starting migrations");

    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("failed to run database migrations")?;

    tracing::info!("Migrations finished");

    Ok(())
}
