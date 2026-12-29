use crate::config::{AppConfig, PasswordHashingConfig};
use crate::infrastructure::argon2_hasher::Argon2PasswordHasher;
use crate::infrastructure::database::{create_pool, run_migrations};
use crate::repository::postgres::user::PgUserRepository;
use crate::service::AuthService;
use crate::transport::grpc::AuthGrpcHandler;
use anyhow::Context;
use proto::auth::v1::auth_service_server::AuthServiceServer;
use sqlx::PgPool;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::signal::unix::{SignalKind, signal};
use tonic::transport::Server;

pub(crate) struct App {
    address: SocketAddr,
    pool: PgPool,
    handler: AuthGrpcHandler,
}

impl App {
    pub(crate) async fn build(config: AppConfig) -> anyhow::Result<Self> {
        let pool = create_pool(&config.database).await?;
        run_migrations(&pool).await?;

        let handler = build_handler(pool.clone(), &config.password_hashing);

        Ok(Self {
            address: config.server.address,
            pool,
            handler,
        })
    }

    pub(crate) async fn run(self) -> anyhow::Result<()> {
        tracing::info!(
            address = %self.address,
            "Starting auth gRPC server"
        );

        let mut interrupt =
            signal(SignalKind::interrupt()).context("failed to register SIGINT handler")?;
        let mut terminate =
            signal(SignalKind::terminate()).context("failed to register SIGTERM handler")?;

        let shutdown = async move {
            let reason = tokio::select! {
                _ = interrupt.recv() => "SIGINT",
                _ = terminate.recv() => "SIGTERM",
            };

            tracing::info!(reason, "Shutting down gRPC server")
        };

        let serve_result = Server::builder()
            .add_service(AuthServiceServer::new(self.handler))
            .serve_with_shutdown(self.address, shutdown)
            .await
            .context("gRPC server failed");

        tracing::info!("Closing postgres connection pool");
        self.pool.close().await;

        tracing::info!("Shutdown complete");
        serve_result
    }
}

fn build_handler(pool: PgPool, config: &PasswordHashingConfig) -> AuthGrpcHandler {
    let user_repo = PgUserRepository::new(pool);
    let password_hasher = Argon2PasswordHasher::new(config.max_concurrent);

    let auth_service = AuthService::new(Arc::new(user_repo), Arc::new(password_hasher));

    AuthGrpcHandler::new(auth_service)
}
