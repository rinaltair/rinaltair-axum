use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePaymentRequest {
    #[validate(length(min = 6, max = 50))]
    pub reference_no: String,
    #[validate(range(min = 1))]
    pub amount: i64,
    #[validate(length(min = 3, max = 3))]
    pub currency: String,
    #[validate(length(min = 3, max = 20))]
    pub status: String,
    #[validate(length(min = 3, max = 100))]
    pub customer_name: String,
    #[validate(email)]
    pub customer_email: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdatePaymentRequest {
    #[validate(length(min = 6, max = 50))]
    pub reference_no: Option<String>,
    #[validate(range(min = 1))]
    pub amount: Option<i64>,
    #[validate(length(min = 3, max = 3))]
    pub currency: Option<String>,
    #[validate(length(min = 3, max = 20))]
    pub status: Option<String>,
    #[validate(length(min = 3, max = 100))]
    pub customer_name: Option<String>,
    #[validate(email)]
    pub customer_email: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaymentResponse {
    pub id: Uuid,
    pub reference_no: String,
    pub amount: i64,
    pub currency: String,
    pub status: String,
    pub customer_name: String,
    pub customer_email: String,
}
