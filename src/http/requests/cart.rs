// src/http/requests/cart.rs
//use laravel::prelude::*;
use serde_json::Value;

#[laravel::input]
#[validate(authenticated)]
pub struct AddToCartInput {
    #[validate(min_value(1))]
    pub quantity: i64,
    pub custom_fields: Option<Value>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCartInput {
    #[validate(required, min_value(1))]
    pub quantity: i64,
}