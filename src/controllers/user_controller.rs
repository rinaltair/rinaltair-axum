use axum::{extract::{Path, State}, http::Request, Json};
use uuid::Uuid;
use validator::Validate;

use crate::{
    config::app::AppState,
    dtos::user_dto::{CreateUserRequest, UpdateUserRequest, UserResponse},
    middleware::auth::require_admin,
    services::user_service::UserService,
    utils::{api_error::AppError, api_response::ApiResponse, jwt::Claims},
};

#[utoipa::path(
    get,
    path = "/api/v1/users",
    tag = "Users",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<UserResponse>>))
)]
pub async fn list_users(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
) -> Result<Json<ApiResponse<Vec<UserResponse>>>, AppError> {
    let claims = request.extensions().get::<Claims>().ok_or(AppError::Unauthorized)?;
    require_admin(claims)?;
    let result = UserService::list(&state).await?;
    Ok(Json(ApiResponse::ok("users fetched", result)))
}

#[utoipa::path(
    get,
    path = "/api/v1/users/{id}",
    tag = "Users",
    params(("id" = Uuid, Path, description = "User ID")),
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<UserResponse>), (status = 404, description = "Not found"))
)]
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    request: Request<axum::body::Body>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let claims = request.extensions().get::<Claims>().ok_or(AppError::Unauthorized)?;
    require_admin(claims)?;
    let result = UserService::get(&state, id).await?;
    Ok(Json(ApiResponse::ok("user fetched", result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/users",
    tag = "Users",
    request_body = CreateUserRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<UserResponse>), (status = 409, description = "Conflict"))
)]
pub async fn create_user(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let claims = request.extensions().get::<Claims>().ok_or(AppError::Unauthorized)?;
    require_admin(claims)?;
    payload.validate()?;
    let result = UserService::create(&state, payload).await?;
    Ok(Json(ApiResponse::ok("user created", result)))
}

#[utoipa::path(
    put,
    path = "/api/v1/users/{id}",
    tag = "Users",
    params(("id" = Uuid, Path, description = "User ID")),
    request_body = UpdateUserRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<UserResponse>), (status = 404, description = "Not found"))
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    request: Request<axum::body::Body>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let claims = request.extensions().get::<Claims>().ok_or(AppError::Unauthorized)?;
    require_admin(claims)?;
    payload.validate()?;
    let result = UserService::update(&state, id, payload).await?;
    Ok(Json(ApiResponse::ok("user updated", result)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}",
    tag = "Users",
    params(("id" = Uuid, Path, description = "User ID")),
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Deleted"), (status = 404, description = "Not found"))
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    request: Request<axum::body::Body>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let claims = request.extensions().get::<Claims>().ok_or(AppError::Unauthorized)?;
    require_admin(claims)?;
    UserService::delete(&state, id).await?;
    Ok(Json(ApiResponse::ok("user deleted", serde_json::json!({}))))
}
