use laravel::model::{model, BelongsTo};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct OauthProvider {
    pub id: u64,
    pub user_id: u64,
    
    // Название провайдера: "email", "telegram", "vk", "yandex", "google" и т.д.
    pub provider: String,
    
    // ID пользователя в системе провайдера (telegram_id, vk_id, email и т.д.)
    pub provider_id: String,
    
    // Дополнительные данные от провайдера
    pub provider_email: Option<String>,
    pub provider_name: Option<String>,
    pub provider_avatar: Option<String>,
    
    // Токены для API-вызовов к провайдеру (если нужны)
    #[serde(skip)]
    pub token: Option<String>,
    #[serde(skip)]
    pub refresh_token: Option<String>,
    pub token_expires_at: Option<Timestamp>,
    
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}