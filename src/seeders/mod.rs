use sqlx::PgPool;

const ADMIN_SEED: &str = include_str!("../../seeders/001_admin_user.sql");
const PAYMENTS_SEED: &str = include_str!("../../seeders/002_sample_payments.sql");

pub async fn run(db: &PgPool) -> anyhow::Result<()> {
    for seed in [ADMIN_SEED, PAYMENTS_SEED] {
        let statements = seed.trim();
        if statements.is_empty() {
            continue;
        }

        sqlx::raw_sql(statements).execute(db).await?;
    }

    Ok(())
}
