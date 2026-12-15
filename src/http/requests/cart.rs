// src/http/requests/cart.rs
use laravel::prelude::*;
use serde_json::Value;

#[laravel::query]
pub struct CartQuery {
    pub session_id: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AddToCartInput {
    //#[validate(required)]
    //pub product_id: u64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    pub custom_fields: Option<Value>,
    #[validate(required)] // Обязателен для идентификации корзины гостя или пользователя
    pub session_id: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateCartInput {
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(required)]
    pub session_id: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RemoveFromCartInput {
    #[validate(required)]
    pub session_id: Option<String>,
}