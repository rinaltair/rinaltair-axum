mod config;
mod controllers;
mod dtos;
mod middleware;
mod models;
mod repositories;
mod routes;
mod seeders;
mod services;
mod utils;

use std::net::{SocketAddr, ToSocketAddrs};

use axum::Router;
use config::{app::AppState, env::Env};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        controllers::health_controller::health,
        controllers::auth_controller::register,
        controllers::auth_controller::login,
        controllers::user_controller::list_users,
        controllers::user_controller::get_user,
        controllers::user_controller::create_user,
        controllers::user_controller::update_user,
        controllers::user_controller::delete_user,
        controllers::payment_controller::list_payments,
        controllers::payment_controller::get_payment,
        controllers::payment_controller::create_payment,
        controllers::payment_controller::update_payment,
        controllers::payment_controller::delete_payment
    ),
    components(
        schemas(
            dtos::auth_dto::RegisterRequest,
            dtos::auth_dto::LoginRequest,
            dtos::auth_dto::AuthResponse,
            dtos::common_dto::EmptyData,
            dtos::common_dto::HealthResponse,
            dtos::user_dto::CreateUserRequest,
            dtos::user_dto::UpdateUserRequest,
            dtos::user_dto::UserResponse,
            dtos::payment_dto::CreatePaymentRequest,
            dtos::payment_dto::UpdatePaymentRequest,
            dtos::payment_dto::PaymentResponse,
            utils::api_response::ApiResponse<dtos::auth_dto::AuthResponse>,
            utils::api_response::ApiResponse<dtos::common_dto::EmptyData>,
            utils::api_response::ApiResponse<dtos::common_dto::HealthResponse>,
            utils::api_response::ApiResponse<dtos::user_dto::UserResponse>,
            utils::api_response::ApiResponse<Vec<dtos::user_dto::UserResponse>>,
            utils::api_response::ApiResponse<dtos::payment_dto::PaymentResponse>,
            utils::api_response::ApiResponse<Vec<dtos::payment_dto::PaymentResponse>>,
            utils::api_response::ApiErrorBody
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "Auth", description = "Authentication endpoints"),
        (name = "System", description = "Operational endpoints"),
        (name = "Users", description = "User management endpoints"),
        (name = "Payments", description = "Payment CRUD endpoints")
    )
)]
struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};

        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            "axum_payment_gateway=debug,tower_http=info".into()
        }))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let env = Env::from_env()?;

    let pool = PgPoolOptions::new()
        .max_connections(env.database_max_connections)
        .connect(&env.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    if env.run_seeders {
        seeders::run(&pool).await?;
    }

    let state = AppState::new(env.clone(), pool);

    let app = Router::new()
        .merge(routes::auth_routes::router(state.clone()))
        .merge(routes::user_routes::router(state.clone()))
        .merge(routes::payment_routes::router(state.clone()))
        .merge(
            SwaggerUi::new("/docs")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        )
        .route("/health", axum::routing::get(controllers::health_controller::health))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::with_status_code(
                    axum::http::StatusCode::REQUEST_TIMEOUT,
                    std::time::Duration::from_secs(30),
                ))
                .layer(CorsLayer::permissive()),
        );

    let addr: SocketAddr = (env.host.as_str(), env.port)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| anyhow::anyhow!("could not resolve bind address"))?;
    tracing::info!("server running on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
