// src/http/handlers/auth.rs
use laravel::prelude::*;
use laravel::model::create;
use laravel::hash;
use serde_json::{json, Value};

use crate::http::requests::auth::{RegisterRequest, LoginRequest};
use crate::models::User;

pub async fn register(Valid(input): Valid<RegisterRequest>) -> laravel::Result<Json<Value>> {
    let exists = User::query()
        .filter(User::email.eq(Some(input.email.clone())))
        .exists()
        .await?;
        
    if exists {
        return Err(laravel::abort(422)); 
    }

    // ДОБАВЛЕНО: .await перед .map_err(), так как hash::make асинхронная
    let hashed_password = hash::make(&input.password).await.map_err(|_| laravel::abort(500))?;
    
    let user = create!(User {
        name: input.name,
        email: Some(input.email),
        password: Some(hashed_password),
        phone: None,
        telegram_id: None,
        username: None,
    }).await?;

    let token = format!("web_token_{}", user.id);

    Ok(Json(json!({
        "success": true,
        "user": { "id": user.id, "name": user.name, "email": user.email },
        "token": token
    })))
}

pub async fn login(Valid(input): Valid<LoginRequest>) -> laravel::Result<Json<Value>> {
    let user = User::query()
        .filter(User::email.eq(Some(input.email.clone())))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(401))?;

    let password_hash = user.password.as_ref().ok_or_else(|| laravel::abort(401))?;
    
    // ДОБАВЛЕНО: .await (убран .map_err, так как hash::check возвращает просто bool после await)
    let is_valid = hash::check(&input.password, password_hash).await;
    
    if !is_valid {
        return Err(laravel::abort(401));
    }

    let token = format!("web_token_{}", user.id);

    Ok(Json(json!({
        "success": true,
        "user": { "id": user.id, "name": user.name, "email": user.email },
        "token": token
    })))
}