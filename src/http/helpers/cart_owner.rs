use laravel::prelude::*;
use laravel::http::header::HeaderMap;
use crate::models::User;
use crate::services::cart::CartOwner;
use tracing::info;

pub async fn extract_cart_owner(
    headers: &HeaderMap,
    session_id: Option<String>,
) -> Option<CartOwner> {
    // Пытаемся извлечь пользователя из токена
    info!("🔍 extract_cart_owner вызвана с session_id: {:?}", session_id);
    
    // 1. Пытаемся извлечь пользователя из токена
    if let Some(auth) = headers.get("authorization") {
        info!("   - Найден Authorization header");
        if let Ok(auth_str) = auth.to_str() {
            info!("   - Authorization значение: {}", auth_str);
            if auth_str.starts_with("Bearer web_token_") {
                let user_id_str = &auth_str[13..];
                if let Ok(user_id) = user_id_str.parse::<u64>() {
                    info!("   - Извлечен user_id: {}", user_id);
                    if let Ok(Some(user)) = User::query()
                        .filter(User::id.eq(user_id))
                        .first()
                        .await
                    {
                        info!("   ✅ Найден пользователь в БД");
                        return Some(CartOwner::User(user));
                    } else {
                        info!("   ❌ Пользователь не найден в БД");
                    }
                } else {
                    info!("   ❌ Не удалось распарсить user_id");
                }
            } else {
                info!("   ❌ Токен не начинается с 'Bearer web_token_'");
            }
        } else {
            info!("   ❌ Не удалось конвертировать header в строку");
        }
    } else {
        info!("   - Authorization header отсутствует (гость)");
    }

    // Если пользователя нет, используем session_id
    session_id.map(CartOwner::Guest)
}