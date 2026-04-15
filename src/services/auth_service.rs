use crate::{
    config::app::AppState,
    dtos::{auth_dto::{AuthResponse, LoginRequest, RegisterRequest}, user_dto::CreateUserRequest},
    repositories::user_repository::UserRepository,
    utils::{api_error::AppError, jwt::generate_token, password::{hash_password, verify_password}},
};

pub struct AuthService;

impl AuthService {
    pub async fn register(state: &AppState, payload: RegisterRequest) -> Result<AuthResponse, AppError> {
        if UserRepository::find_by_email(&state.db, &payload.email).await?.is_some() {
            return Err(AppError::Conflict("email already exists".into()));
        }

        let password_hash = hash_password(&payload.password).map_err(|_| AppError::Internal)?;
        let user = UserRepository::create(
            &state.db,
            &CreateUserRequest {
                name: payload.name,
                email: payload.email,
                password: String::new(),
                role: "merchant".into(),
            },
            &password_hash,
        )
        .await?;

        let access_token = generate_token(
            user.id,
            user.email,
            user.role,
            &state.env.jwt_secret,
            state.env.jwt_exp_minutes,
        )
        .map_err(|_| AppError::Internal)?;

        Ok(AuthResponse { access_token, token_type: "Bearer".into() })
    }

    pub async fn login(state: &AppState, payload: LoginRequest) -> Result<AuthResponse, AppError> {
        let user = UserRepository::find_by_email(&state.db, &payload.email)
            .await?
            .ok_or(AppError::Unauthorized)?;

        let is_valid = verify_password(&payload.password, &user.password_hash)
            .map_err(|_| AppError::Unauthorized)?;

        if !is_valid {
            return Err(AppError::Unauthorized);
        }

        let access_token = generate_token(
            user.id,
            user.email,
            user.role,
            &state.env.jwt_secret,
            state.env.jwt_exp_minutes,
        )
        .map_err(|_| AppError::Internal)?;

        Ok(AuthResponse { access_token, token_type: "Bearer".into() })
    }
}
