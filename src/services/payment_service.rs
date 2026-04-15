use uuid::Uuid;

use crate::{
    config::app::AppState,
    dtos::payment_dto::{CreatePaymentRequest, PaymentResponse, UpdatePaymentRequest},
    repositories::payment_repository::PaymentRepository,
    utils::api_error::AppError,
};

pub struct PaymentService;

impl PaymentService {
    pub async fn list(state: &AppState) -> Result<Vec<PaymentResponse>, AppError> {
        let payments = PaymentRepository::list(&state.db).await?;
        Ok(payments.into_iter().map(Self::to_response).collect())
    }

    pub async fn get(state: &AppState, id: Uuid) -> Result<PaymentResponse, AppError> {
        let payment = PaymentRepository::find_by_id(&state.db, id).await?.ok_or(AppError::NotFound)?;
        Ok(Self::to_response(payment))
    }

    pub async fn create(state: &AppState, payload: CreatePaymentRequest) -> Result<PaymentResponse, AppError> {
        let payment = PaymentRepository::create(&state.db, &payload).await?;
        Ok(Self::to_response(payment))
    }

    pub async fn update(state: &AppState, id: Uuid, payload: UpdatePaymentRequest) -> Result<PaymentResponse, AppError> {
        let payment = PaymentRepository::update(&state.db, id, &payload).await?.ok_or(AppError::NotFound)?;
        Ok(Self::to_response(payment))
    }

    pub async fn delete(state: &AppState, id: Uuid) -> Result<(), AppError> {
        let deleted = PaymentRepository::delete(&state.db, id).await?;
        if !deleted {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    fn to_response(payment: crate::models::payment::Payment) -> PaymentResponse {
        PaymentResponse {
            id: payment.id,
            reference_no: payment.reference_no,
            amount: payment.amount,
            currency: payment.currency,
            status: payment.status,
            customer_name: payment.customer_name,
            customer_email: payment.customer_email,
        }
    }
}
