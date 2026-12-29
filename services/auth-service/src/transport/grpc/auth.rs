use crate::service::{AuthService, RegisterCommand};
use proto::auth::v1::auth_service_server::AuthService as AuthGrpcService;
use proto::auth::v1::{
    AuthResponse, LoginRequest, LogoutRequest, RefreshTokenRequest, RegisterRequest,
};
use tonic::{Request, Response, Status};

pub(crate) struct AuthGrpcHandler {
    auth_service: AuthService,
}

impl AuthGrpcHandler {
    pub(crate) fn new(auth_service: AuthService) -> Self {
        Self { auth_service }
    }
}

#[tonic::async_trait]
impl AuthGrpcService for AuthGrpcHandler {
    async fn register(
        &self,
        request: Request<RegisterRequest>,
    ) -> Result<Response<AuthResponse>, Status> {
        let request = request.into_inner();

        let command = RegisterCommand::try_new(
            request.email,
            request.password,
            request.first_name,
            request.last_name,
        )?;

        let user_id = self.auth_service.register(command).await?;

        let response = AuthResponse {
            user_id: user_id.to_string(),
            tokens: None,
        };

        Ok(Response::new(response))
    }

    async fn login(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<AuthResponse>, Status> {
        Err(Status::unimplemented("not implemented yet"))
    }

    async fn logout(&self, request: Request<LogoutRequest>) -> Result<Response<()>, Status> {
        Err(Status::unimplemented("not implemented yet"))
    }

    async fn refresh_token(
        &self,
        request: Request<RefreshTokenRequest>,
    ) -> Result<Response<AuthResponse>, Status> {
        Err(Status::unimplemented("not implemented yet"))
    }
}
