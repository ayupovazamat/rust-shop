// src/models/product.rs
use laravel::model::{model, HasMany};
use laravel::time::Timestamp;

use crate::models::Cart;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub price: i64,             // Цена в копейках
    pub category_id: Option<u64>,
    pub product_type_id: Option<u64>,
    pub platform_id: Option<u64>,
    pub user_id: Option<u64>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub carts: HasMany<Cart>,
}