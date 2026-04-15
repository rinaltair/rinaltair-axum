use axum::{middleware, routing::get, Router};

use crate::{config::app::AppState, controllers::payment_controller, middleware::auth::jwt_auth_middleware};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/payments", get(payment_controller::list_payments).post(payment_controller::create_payment))
        .route(
            "/api/v1/payments/{id}",
            get(payment_controller::get_payment)
                .put(payment_controller::update_payment)
                .delete(payment_controller::delete_payment),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), jwt_auth_middleware))
        .with_state(state)
}
