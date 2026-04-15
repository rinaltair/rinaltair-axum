use uuid::Uuid;

use crate::{
    config::app::AppState,
    dtos::user_dto::{CreateUserRequest, UpdateUserRequest, UserResponse},
    repositories::user_repository::UserRepository,
    utils::{api_error::AppError, password::hash_password},
};

pub struct UserService;

impl UserService {
    pub async fn list(state: &AppState) -> Result<Vec<UserResponse>, AppError> {
        let users = UserRepository::list(&state.db).await?;
        Ok(users.into_iter().map(Self::to_response).collect())
    }

    pub async fn get(state: &AppState, id: Uuid) -> Result<UserResponse, AppError> {
        let user = UserRepository::find_by_id(&state.db, id).await?.ok_or(AppError::NotFound)?;
        Ok(Self::to_response(user))
    }

    pub async fn create(state: &AppState, payload: CreateUserRequest) -> Result<UserResponse, AppError> {
        if UserRepository::find_by_email(&state.db, &payload.email).await?.is_some() {
            return Err(AppError::Conflict("email already exists".into()));
        }

        let password_hash = hash_password(&payload.password).map_err(|_| AppError::Internal)?;
        let user = UserRepository::create(&state.db, &payload, &password_hash).await?;
        Ok(Self::to_response(user))
    }

    pub async fn update(state: &AppState, id: Uuid, mut payload: UpdateUserRequest) -> Result<UserResponse, AppError> {
        if let Some(password) = payload.password.take() {
            payload.password = Some(hash_password(&password).map_err(|_| AppError::Internal)?);
        }

        let user = UserRepository::update(&state.db, id, &payload).await?.ok_or(AppError::NotFound)?;
        Ok(Self::to_response(user))
    }

    pub async fn delete(state: &AppState, id: Uuid) -> Result<(), AppError> {
        let deleted = UserRepository::delete(&state.db, id).await?;
        if !deleted {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    fn to_response(user: crate::models::user::User) -> UserResponse {
        UserResponse {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
        }
    }
}
