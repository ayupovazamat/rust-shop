use laravel::prelude::*;
use laravel::model::create;
use serde_json::{json, Value};

use crate::http::requests::telegram::TelegramAuthRequest;
use crate::models::User;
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

    let telegram_id = tg_user["id"].as_u64().ok_or_else(|| laravel::abort(400))? as i64;
    let first_name = tg_user["first_name"].as_str().unwrap_or("Telegram User").to_string();
    let username = tg_user["username"].as_str().map(|s| s.to_string());

    let mut user = User::query()
        .filter(User::telegram_id.eq(Some(telegram_id)))
        .first()
        .await?;

    if user.is_none() {
        user = Some(create!(User {
            name: first_name,
            email: Some(format!("tg_{}@telegram.local", telegram_id)),
            password: None, // <-- ИСПРАВЛЕНО: Telegram-юзеры не имеют пароля при первой авторизации
            phone: None,    // <-- ДОБАВЛЕНО: соответствует модели
            telegram_id: Some(telegram_id),
            username: username,
            //vk_id: None,
            //is_temporary: false,
        }).await?);
    }

    let user = user.unwrap();

    Ok(Json(json!({
        "success": true,
        "message": "Authenticated successfully",
        "user": {
            "id": user.id,
            "name": user.name,
            "telegram_id": user.telegram_id,
            "username": user.username,
        },
        "token": format!("tg_token_{}", user.id)
    })))
}