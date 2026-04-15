use axum::{extract::{Extension, Path, State}, Json};
use uuid::Uuid;
use validator::Validate;

use crate::{
    config::app::AppState,
    dtos::common_dto::EmptyData,
    dtos::payment_dto::{CreatePaymentRequest, PaymentResponse, UpdatePaymentRequest},
    services::payment_service::PaymentService,
    utils::{api_error::AppError, api_response::ApiResponse, jwt::Claims},
};

#[utoipa::path(
    get,
    path = "/api/v1/payments",
    tag = "Payments",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<PaymentResponse>>))
)]
pub async fn list_payments(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<ApiResponse<Vec<PaymentResponse>>>, AppError> {
    let result = PaymentService::list(&state).await?;
    Ok(Json(ApiResponse::ok("payments fetched", result)))
}

#[utoipa::path(
    get,
    path = "/api/v1/payments/{id}",
    tag = "Payments",
    params(("id" = Uuid, Path, description = "Payment ID")),
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<PaymentResponse>), (status = 404, description = "Not found"))
)]
pub async fn get_payment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<ApiResponse<PaymentResponse>>, AppError> {
    let result = PaymentService::get(&state, id).await?;
    Ok(Json(ApiResponse::ok("payment fetched", result)))
}

#[utoipa::path(
    post,
    path = "/api/v1/payments",
    tag = "Payments",
    request_body = CreatePaymentRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<PaymentResponse>))
)]
pub async fn create_payment(
    State(state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<Json<ApiResponse<PaymentResponse>>, AppError> {
    payload.validate()?;
    let result = PaymentService::create(&state, payload).await?;
    Ok(Json(ApiResponse::ok("payment created", result)))
}

#[utoipa::path(
    put,
    path = "/api/v1/payments/{id}",
    tag = "Payments",
    params(("id" = Uuid, Path, description = "Payment ID")),
    request_body = UpdatePaymentRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<PaymentResponse>), (status = 404, description = "Not found"))
)]
pub async fn update_payment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(_claims): Extension<Claims>,
    Json(payload): Json<UpdatePaymentRequest>,
) -> Result<Json<ApiResponse<PaymentResponse>>, AppError> {
    payload.validate()?;
    let result = PaymentService::update(&state, id, payload).await?;
    Ok(Json(ApiResponse::ok("payment updated", result)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/payments/{id}",
    tag = "Payments",
    params(("id" = Uuid, Path, description = "Payment ID")),
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Deleted", body = ApiResponse<EmptyData>), (status = 404, description = "Not found"))
)]
pub async fn delete_payment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Extension(_claims): Extension<Claims>,
) -> Result<Json<ApiResponse<EmptyData>>, AppError> {
    PaymentService::delete(&state, id).await?;
    Ok(Json(ApiResponse::ok("payment deleted", EmptyData {})))
}
