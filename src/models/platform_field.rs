use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct PlatformField {
    pub id: u64,
    pub platform_id: u64,
    pub field_name: String,
    pub field_label: String,
    pub field_type: String,
    pub validation: Option<String>,
    pub field_image: Option<String>,
    pub options: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}