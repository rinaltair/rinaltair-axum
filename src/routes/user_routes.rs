use axum::{middleware, routing::{delete, get, post, put}, Router};

use crate::{config::app::AppState, controllers::user_controller, middleware::auth::jwt_auth_middleware};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/users", get(user_controller::list_users).post(user_controller::create_user))
        .route("/api/v1/users/{id}", get(user_controller::get_user).put(user_controller::update_user).delete(user_controller::delete_user))
        .route_layer(middleware::from_fn_with_state(state.clone(), jwt_auth_middleware))
        .with_state(state)
}
