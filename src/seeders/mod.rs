use sqlx::PgPool;

use crate::utils::password::hash_password;

const PAYMENTS_SEED: &str = include_str!("../../seeders/002_sample_payments.sql");

pub async fn run(db: &PgPool) -> anyhow::Result<()> {
    seed_admin_user(db).await?;
    seed_sql_file(db, PAYMENTS_SEED).await?;

    Ok(())
}

async fn seed_admin_user(db: &PgPool) -> anyhow::Result<()> {
    let password = std::env::var("SEED_ADMIN_PASSWORD")
        .unwrap_or_else(|_| "admin123456".to_string());
    let password_hash = hash_password(&password)?;

    sqlx::query(
        r#"INSERT INTO users (name, email, password_hash, role)
           VALUES ($1, $2, $3, $4)
           ON CONFLICT (email) DO UPDATE
           SET name = EXCLUDED.name,
               password_hash = EXCLUDED.password_hash,
               role = EXCLUDED.role"#,
    )
    .bind("Admin")
    .bind("admin@example.com")
    .bind(password_hash)
    .bind("admin")
    .execute(db)
    .await?;

    Ok(())
}

async fn seed_sql_file(db: &PgPool, seed: &str) -> anyhow::Result<()> {
    let statements = seed.trim();
    if statements.is_empty() {
        return Ok(());
    }

    sqlx::raw_sql(statements).execute(db).await?;
    Ok(())
}
