// src/http/handlers/cart.rs
use laravel::prelude::*;
use laravel::model::{create, update};
use serde_json::json;

use crate::http::requests::cart::{AddToCartInput, UpdateCartInput};
use crate::models::{Cart, Product, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let cart_items = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)))
        .with(Cart::product)
        .get()
        .await?;

    // Теперь это работает идеально, так как quantity это i64
    let cart_count: i64 = cart_items.iter().map(|c| c.quantity).sum();

    Ok(Json(json!({
        "success": true,
        "cart": cart_items,
        "cartCount": cart_count
    })))
}

pub async fn add_to_cart(
    Authenticated(user): Authenticated<User>,
    product: Product, 
    Valid(input): Valid<AddToCartInput>, 
) -> laravel::Result<Json<serde_json::Value>> {
    
    let existing_cart = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product.id))
        .first()
        .await?;

    if let Some(mut cart_item) = existing_cart {
        // Извлекаем значения ДО вызова макроса, чтобы избежать partial move
        let new_quantity = cart_item.quantity + input.quantity;
        let new_custom_fields = input.custom_fields.or(cart_item.custom_fields.clone());
        
        update!(cart_item {
            quantity: new_quantity,
            custom_fields: new_custom_fields,
        }).await?;
    } else {
        create!(Cart {
            user_id: Some(user.id),
            product_id: product.id,
            quantity: input.quantity,
            custom_fields: input.custom_fields,
        }).await?;
    }

    let cart_count = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)))
        .sum::<i64>(Cart::quantity)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар успешно добавлен в корзину",
        "cartCount": cart_count
    })))
}

pub async fn update_cart(
    Authenticated(user): Authenticated<User>,
    product: Product,
    Valid(input): Valid<UpdateCartInput>, 
) -> laravel::Result<Json<serde_json::Value>> {
    
    let mut cart_item = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    update!(cart_item {
        quantity: input.quantity
    }).await?;

    let cart_count = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)))
        .sum::<i64>(Cart::quantity)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Количество товара успешно обновлено",
        "cartCount": cart_count
    })))
}

pub async fn remove_from_cart(
    Authenticated(user): Authenticated<User>,
    product: Product,
) -> laravel::Result<Json<serde_json::Value>> {
    
    let cart_item = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    cart_item.delete().await?;

    let cart_count = Cart::query()
        .filter(Cart::user_id.eq(Some(user.id)))
        .sum::<i64>(Cart::quantity)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар успешно удален из корзины",
        "cartCount": cart_count
    })))
}