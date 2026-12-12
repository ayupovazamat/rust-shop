use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutInitiateRequest {
    #[validate(required, min_length(5))]
    pub contact: String, // Email или телефон
    pub shipping_address: Option<String>,
    pub payment_method: String,
    pub session_id: Option<String>, // Для гостей
}

#[laravel::input]
#[validate(anyone)]
pub struct CheckoutVerifyRequest {
    #[validate(required)]
    pub user_id: u64,
    #[validate(required, min_length(6), max_length(6))]
    pub code: String,
    pub session_id: Option<String>,
    pub shipping_address: Option<String>,
    pub payment_method: String,
}