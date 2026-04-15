use axum::{routing::post, Router};

use crate::{config::app::AppState, controllers::auth_controller};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/auth/register", post(auth_controller::register))
        .route("/api/v1/auth/login", post(auth_controller::login))
        .with_state(state)
}
