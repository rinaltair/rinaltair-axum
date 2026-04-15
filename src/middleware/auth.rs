use axum::{
    extract::State,
    http::{header, HeaderMap, Request},
    middleware::Next,
    response::Response,
};

use crate::{config::app::AppState, utils::{api_error::AppError, jwt::{verify_token, Claims}}};

pub async fn jwt_auth_middleware(
    State(state): State<AppState>,
    mut request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_bearer_token(request.headers())?;
    let claims = verify_token(token, &state.env.jwt_secret).map_err(|_| AppError::Unauthorized)?;
    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}

fn extract_bearer_token(headers: &HeaderMap) -> Result<&str, AppError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;

    value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
        .ok_or(AppError::Unauthorized)
}

pub fn require_admin(claims: &Claims) -> Result<(), AppError> {
    if claims.role.eq_ignore_ascii_case("admin") {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}
