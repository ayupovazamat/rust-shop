// src/models/order_item.rs
use laravel::model::{model, BelongsTo};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{Order, Product};

#[model]
pub struct OrderItem {
    pub id: u64,
    pub order_id: u64,
    pub product_id: u64,
    pub product_name: String,       // Снимок названия на момент покупки
    pub unit_price: i64,            // Снимок цены на момент покупки
    pub quantity: i64,
    pub subtotal: i64,              // unit_price * quantity
    pub product_data: Option<Value>, // Полный снимок данных товара (JSON)
    pub custom_fields: Option<Value>, // Ввод пользователя (логин, сервер и т.д.)
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}