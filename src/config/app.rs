use sqlx::PgPool;

use super::env::Env;

#[derive(Clone)]
pub struct AppState {
    pub env: Env,
    pub db: PgPool,
}

impl AppState {
    pub fn new(env: Env, db: PgPool) -> Self {
        Self { env, db }
    }
}
