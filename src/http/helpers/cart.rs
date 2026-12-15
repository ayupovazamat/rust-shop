use laravel::prelude::*;
use laravel::http::header::HeaderMap;
use crate::models::User;
use crate::services::cart::CartOwner;

pub async fn extract_cart_owner(
    headers: &HeaderMap,
    session_id: Option<String>,
) -> Option<CartOwner> {
    // Пытаемся извлечь пользователя из токена
    if let Some(auth) = headers.get("authorization") {
        if let Ok(auth_str) = auth.to_str() {
            if auth_str.starts_with("Bearer web_token_") {
                let user_id_str = &auth_str[13..];
                if let Ok(user_id) = user_id_str.parse::<u64>() {
                    if let Ok(Some(user)) = User::query()
                        .filter(User::id.eq(user_id))
                        .first()
                        .await
                    {
                        return Some(CartOwner::User(user));
                    }
                }
            }
        }
    }

    // Если пользователя нет, используем session_id
    session_id.map(CartOwner::Guest)
}