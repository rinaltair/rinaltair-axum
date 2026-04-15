use std::env;

#[derive(Clone, Debug)]
pub struct Env {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub database_max_connections: u32,
    pub run_seeders: bool,
    pub jwt_secret: String,
    pub jwt_exp_minutes: i64,
}

impl Env {
    pub fn from_env() -> anyhow::Result<Self> {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "DEV".into());

        Ok(Self {
            host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()?,
            database_url: resolve_database_url(&app_env)?,
            database_max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".into())
                .parse()?,
            run_seeders: env::var("RUN_SEEDERS")
                .unwrap_or_else(|_| "false".into())
                .parse()?,
            jwt_secret: env::var("JWT_SECRET")?,
            jwt_exp_minutes: env::var("JWT_EXP_MINUTES")
                .unwrap_or_else(|_| "60".into())
                .parse()?,
        })
    }
}

fn resolve_database_url(app_env: &str) -> anyhow::Result<String> {
    if let Ok(url) = env::var("DATABASE_URL") {
        return Ok(url);
    }

    let prefix = match app_env.to_ascii_uppercase().as_str() {
        "dev" | "developement" | "DEV" | "DEVELOPMENT" => "DEV",
        "stg" | "staging" | "STG" | "STAGING" => "STG",
        "prod" | "production" | "PROD" | "PRODUCTION" => "PROD",
        other => anyhow::bail!(
            "unsupported APP_ENV `{other}`; expected DEV, STG, or PROD"
        ),
    };

    let host = env::var(format!("{prefix}_DB_HOST"))?;
    let port = env::var(format!("{prefix}_DB_PORT"))?;
    let name = env::var(format!("{prefix}_DB_NAME"))?;
    let user = env::var(format!("{prefix}_DB_USER"))?;
    let password = env::var(format!("{prefix}_DB_PASSWORD"))?;

    Ok(format!(
        "postgres://{user}:{password}@{host}:{port}/{name}"
    ))
}
