use crate::config::{AppConfig, PasswordHashingConfig};
use crate::domain::session_policy::SessionPolicy;
use crate::infrastructure::argon2_hasher::Argon2PasswordHasher;
use crate::infrastructure::database::{create_pool, run_migrations};
use crate::infrastructure::jwt::{JwtTokenIssuer, load_encoding_key};
use crate::infrastructure::refresh_token::SecureRefreshTokenProvider;
use crate::repository::postgres::registration::PgRegistrationRepository;
use crate::repository::postgres::session::PgRefreshSessionRepository;
use crate::repository::postgres::user::PgUserRepository;
use crate::service::{AuthService, SessionService};
use crate::transport::grpc::AuthGrpcHandler;
use anyhow::Context;
use common::BlockingExecutor;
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

        let policy = SessionPolicy::try_from(&config.session)?;
        let key = load_encoding_key(&config.jwt.private_key_path).await?;

        let issuer = JwtTokenIssuer::new(
            key,
            config.jwt.issuer,
            config.jwt.audience,
            config.jwt.access_token_ttl_secs,
            BlockingExecutor::new(config.jwt.max_concurrent),
        );

        let handler = build_handler(pool.clone(), &config.password_hashing, issuer, policy);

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

fn build_handler(
    pool: PgPool,
    config: &PasswordHashingConfig,
    issuer: JwtTokenIssuer,
    policy: SessionPolicy,
) -> AuthGrpcHandler {
    let user_repo = PgUserRepository::new(pool.clone());

    let password_executor = BlockingExecutor::new(config.max_concurrent);
    let password_hasher = Argon2PasswordHasher::new(password_executor);
    let registration_repo = PgRegistrationRepository::new(pool.clone());

    let session_repo = PgRefreshSessionRepository::new(pool);
    let refresh_token_provider = SecureRefreshTokenProvider;

    let session_service = SessionService::new(
        Arc::new(session_repo),
        Arc::new(refresh_token_provider),
        Arc::new(issuer),
        policy,
    );

    let auth_service = AuthService::new(
        Arc::new(user_repo),
        Arc::new(password_hasher),
        Arc::new(registration_repo),
        session_service,
    );

    AuthGrpcHandler::new(Arc::new(auth_service))
}
