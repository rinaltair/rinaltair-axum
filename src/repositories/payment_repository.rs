use sqlx::PgPool;
use uuid::Uuid;

use crate::{dtos::payment_dto::{CreatePaymentRequest, UpdatePaymentRequest}, models::payment::Payment};

pub struct PaymentRepository;

impl PaymentRepository {
    pub async fn list(db: &PgPool) -> Result<Vec<Payment>, sqlx::Error> {
        sqlx::query_as::<_, Payment>(
            r#"SELECT id, reference_no, amount, currency, status, customer_name, customer_email, created_at, updated_at
               FROM payments ORDER BY created_at DESC"#,
        )
        .fetch_all(db)
        .await
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<Payment>, sqlx::Error> {
        sqlx::query_as::<_, Payment>(
            r#"SELECT id, reference_no, amount, currency, status, customer_name, customer_email, created_at, updated_at
               FROM payments WHERE id = $1"#,
        )
        .bind(id)
        .fetch_optional(db)
        .await
    }

    pub async fn create(db: &PgPool, payload: &CreatePaymentRequest) -> Result<Payment, sqlx::Error> {
        sqlx::query_as::<_, Payment>(
            r#"INSERT INTO payments (reference_no, amount, currency, status, customer_name, customer_email)
               VALUES ($1, $2, $3, $4, $5, $6)
               RETURNING id, reference_no, amount, currency, status, customer_name, customer_email, created_at, updated_at"#,
        )
        .bind(&payload.reference_no)
        .bind(payload.amount)
        .bind(&payload.currency)
        .bind(&payload.status)
        .bind(&payload.customer_name)
        .bind(&payload.customer_email)
        .fetch_one(db)
        .await
    }

    pub async fn update(db: &PgPool, id: Uuid, payload: &UpdatePaymentRequest) -> Result<Option<Payment>, sqlx::Error> {
        sqlx::query_as::<_, Payment>(
            r#"UPDATE payments
               SET reference_no = COALESCE($2, reference_no),
                   amount = COALESCE($3, amount),
                   currency = COALESCE($4, currency),
                   status = COALESCE($5, status),
                   customer_name = COALESCE($6, customer_name),
                   customer_email = COALESCE($7, customer_email),
                   updated_at = NOW()
               WHERE id = $1
               RETURNING id, reference_no, amount, currency, status, customer_name, customer_email, created_at, updated_at"#,
        )
        .bind(id)
        .bind(payload.reference_no.as_deref())
        .bind(payload.amount)
        .bind(payload.currency.as_deref())
        .bind(payload.status.as_deref())
        .bind(payload.customer_name.as_deref())
        .bind(payload.customer_email.as_deref())
        .fetch_optional(db)
        .await
    }

    pub async fn delete(db: &PgPool, id: Uuid) -> Result<bool, sqlx::Error> {
        let res = sqlx::query("DELETE FROM payments WHERE id = $1")
            .bind(id)
            .execute(db)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
