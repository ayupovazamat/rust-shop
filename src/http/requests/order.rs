// src/http/requests/order.rs
use laravel::prelude::*;
use serde_json::Value;

#[laravel::input]
#[validate(authenticated)]
pub struct CheckoutRequest {
    // ID товаров в корзине, которые пользователь хочет купить
    #[validate(required)]
    pub selected_items: Vec<u64>,
    
    pub payment_method: Option<String>,
    pub shipping_address: Option<Value>, // Для цифровых товаров может быть пустым или содержать email
}