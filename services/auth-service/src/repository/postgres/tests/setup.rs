use anyhow::Context;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{ContainerAsync, ImageExt, runners::AsyncRunner},
};

pub(super) struct TestContext {
    _container: ContainerAsync<Postgres>,
    pub pool: PgPool,
}

impl TestContext {
    pub async fn new() -> anyhow::Result<Self> {
        let container = Postgres::default()
            .with_tag("17-alpine")
            .start()
            .await
            .context("cannot run container")?;

        let host = container.get_host().await.context("cannot get host")?;
        let port = container
            .get_host_port_ipv4(5432)
            .await
            .context("cannot get port")?;

        let database_url = format!("postgres://postgres:postgres@{host}:{port}/postgres");

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .context("cannot create pool")?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .context("cannot do migrations")?;

        Ok(Self {
            _container: container,
            pool,
        })
    }
}
