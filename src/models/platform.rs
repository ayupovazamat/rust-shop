use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Platform {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}