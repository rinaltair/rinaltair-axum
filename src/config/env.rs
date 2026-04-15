use std::env;

#[derive(Clone, Debug)]
pub struct Env {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub database_max_connections: u32,
    pub jwt_secret: String,
    pub jwt_exp_minutes: i64,
}

impl Env {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()?,
            database_url: env::var("DATABASE_URL")?,
            database_max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".into())
                .parse()?,
            jwt_secret: env::var("JWT_SECRET")?,
            jwt_exp_minutes: env::var("JWT_EXP_MINUTES")
                .unwrap_or_else(|_| "60".into())
                .parse()?,
        })
    }
}
