// src/http/requests/telegram.rs
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct TelegramAuthRequest {
    #[validate(required)]
    pub init_data: String,
}