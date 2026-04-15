use axum::Json;

use crate::{
    dtos::common_dto::HealthResponse,
    utils::api_response::ApiResponse,
};

#[utoipa::path(
    get,
    path = "/health",
    tag = "System",
    responses(
        (status = 200, description = "Health check status", body = ApiResponse<HealthResponse>)
    )
)]
pub async fn health() -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::ok(
        "service healthy",
        HealthResponse {
            status: "ok".to_string(),
        },
    ))
}
