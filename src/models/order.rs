// src/models/order.rs
use laravel::model::{model, BelongsTo, HasMany};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{User, OrderItem};

#[model]
pub struct Order {
    pub id: u64,
    pub order_number: String,
    pub user_id: u64,
    pub total_amount: i64,          // Сумма в копейках
    pub currency: String,
    pub status: String,             // "pending", "paid", "cancelled"
    pub payment_method: Option<String>,
    pub payment_status: String,     // "pending", "success", "failed"
    pub transaction_id: Option<String>,
    pub shipping_address: Option<Value>,
    pub completed_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[has_many]
    pub items: HasMany<OrderItem>,
}