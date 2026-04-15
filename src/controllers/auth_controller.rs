use axum::{extract::State, Json};
use validator::Validate;

use crate::{
    config::app::AppState,
    dtos::auth_dto::{AuthResponse, LoginRequest, RegisterRequest},
    services::auth_service::AuthService,
    utils::{api_error::AppError, api_response::ApiResponse},
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    request_body = RegisterRequest,
    tag = "Auth",
    responses(
        (status = 200, description = "User registered", body = ApiResponse<AuthResponse>),
        (status = 400, description = "Bad request"),
        (status = 409, description = "Email already exists")
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    payload.validate()?;
    let result = AuthService::register(&state, payload).await?;
    Ok(Json(ApiResponse::ok("register success", result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    tag = "Auth",
    responses(
        (status = 200, description = "Login success", body = ApiResponse<AuthResponse>),
        (status = 401, description = "Unauthorized")
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    payload.validate()?;
    let result = AuthService::login(&state, payload).await?;
    Ok(Json(ApiResponse::ok("login success", result)))
}
