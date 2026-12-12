// src/http/handlers/telegram.rs
use laravel::prelude::*;
use laravel::model::create;
use serde_json::{json, Value};

use crate::http::requests::telegram::TelegramAuthRequest;
use crate::models::{User, OauthProvider};
use crate::services::telegram::validate_telegram_init_data;

pub async fn auth(
    Valid(input): Valid<TelegramAuthRequest>,
) -> laravel::Result<Json<Value>> {
    
    let bot_token = std::env::var("TELEGRAM_BOT_TOKEN")
        .unwrap_or_else(|_| "YOUR_BOT_TOKEN_HERE".to_string());

    let parsed_data = validate_telegram_init_data(&input.init_data, &bot_token)
        .map_err(|_| laravel::abort(401))?;

    let user_json_str = parsed_data.get("user").ok_or_else(|| laravel::abort(400))?;
    let tg_user: serde_json::Value = serde_json::from_str(user_json_str)
        .map_err(|_| laravel::abort(400))?;

    let telegram_id = tg_user["id"].as_u64().ok_or_else(|| laravel::abort(400))?.to_string();
    let first_name = tg_user["first_name"].as_str().unwrap_or("Telegram User").to_string();

    let existing_provider = OauthProvider::query()
        .filter(OauthProvider::provider.eq("telegram".to_string()) & OauthProvider::provider_id.eq(telegram_id.clone()))
        .first()
        .await?;

    let user = if let Some(provider) = existing_provider {
        User::query()
            .filter(User::id.eq(provider.user_id))
            .first()
            .await?
            .ok_or_else(|| laravel::abort(500))?
    } else {
        let new_user = create!(User {
            name: first_name.clone(),
            email: None,
            phone: None,
            avatar: None,
            password: None,
        }).await?;

        create!(OauthProvider {
            user_id: new_user.id,
            provider: "telegram".to_string(),
            provider_id: telegram_id.clone(),
            provider_email: None,
            provider_name: Some(first_name),
            provider_avatar: None,
            token: None,
            refresh_token: None,
            token_expires_at: None,
        }).await?;

        new_user
    };

    // Генерируем токен в том же формате, что и в src/http/handlers/auth.rs
    let token = format!("web_token_{}", user.id);

    Ok(Json(json!({
        "success": true,
        "message": "Authenticated successfully via Telegram",
        "user": {
            "id": user.id,
            "name": user.name,
        },
        "token": token // <-- Фронтенд сохранит этот токен
    })))
}