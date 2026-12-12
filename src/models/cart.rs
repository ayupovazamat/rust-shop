// src/models/cart.rs
use laravel::model::{model, BelongsTo};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{User, Product};

#[model]
pub struct Cart {
    pub id: u64,
    pub user_id: Option<u64>,
    pub session_id: Option<String>,
    pub product_id: u64,
    pub quantity: i64,
    pub custom_fields: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    // ИСПРАВЛЕНО: BelongsTo<Option<User>>
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}