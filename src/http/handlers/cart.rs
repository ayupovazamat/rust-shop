use laravel::prelude::*;
use laravel::http::header::HeaderMap;
use serde::Deserialize;
use serde_json::json;

use crate::http::helpers::cart_owner::extract_cart_owner;
use crate::http::requests::cart::{CartQuery, AddToCartInput, UpdateCartInput};
use crate::models::Product;
use crate::services::cart::CartService;




// GET /api/cart
pub async fn index(
    headers: HeaderMap,
    Query(query): Query<CartQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let owner = extract_cart_owner(&headers, query.session_id)
        .await
        .ok_or_else(|| laravel::abort(400))?;

    let cart_items = CartService::get_cart(&owner).await?;

    let mut items_with_products = Vec::new();
    for item in cart_items {
        if let Some(product) = Product::query()
            .filter(Product::id.eq(item.product_id))
            .first()
            .await?
        {
            items_with_products.push(json!({
                "id": item.id,
                "product": product,
                "quantity": item.quantity,
                "custom_fields": item.custom_fields
            }));
        }
    }

    let cart_count: i64 = items_with_products
        .iter()
        .map(|item| item["quantity"].as_i64().unwrap_or(0))
        .sum();

    Ok(Json(json!({
        "success": true,
        "cart": items_with_products,
        "cartCount": cart_count
    })))
}

// POST /api/cart/add/{product}
pub async fn add_to_cart(
    headers: HeaderMap,
    Query(query): Query<CartQuery>,
    product: Product,
    Valid(input): Valid<AddToCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let owner = extract_cart_owner(&headers, query.session_id)
        .await
        .ok_or_else(|| laravel::abort(400))?;

    CartService::add_to_cart(&owner, &product, input.quantity, input.custom_fields).await?;
    let cart_count = CartService::get_cart_count(&owner).await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар добавлен",
        "cartCount": cart_count
    })))
}

// PUT /api/cart/update/{product}
pub async fn update_cart(
    headers: HeaderMap,
    Query(query): Query<CartQuery>,
    product: Product,
    Valid(input): Valid<UpdateCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let owner = extract_cart_owner(&headers, query.session_id)
        .await
        .ok_or_else(|| laravel::abort(400))?;

    CartService::update_cart_item(&owner, product.id, input.quantity).await?;
    let cart_count = CartService::get_cart_count(&owner).await?;

    Ok(Json(json!({
        "success": true,
        "message": "Корзина обновлена",
        "cartCount": cart_count
    })))
}

// DELETE /api/cart/remove/{product}
pub async fn remove_from_cart(
    headers: HeaderMap,
    Query(query): Query<CartQuery>,
    product: Product,
) -> laravel::Result<Json<serde_json::Value>> {
    let owner = extract_cart_owner(&headers, query.session_id)
        .await
        .ok_or_else(|| laravel::abort(400))?;

    CartService::remove_from_cart(&owner, product.id).await?;
    let cart_count = CartService::get_cart_count(&owner).await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар удален",
        "cartCount": cart_count
    })))
}
/*
// src/http/handlers/cart.rs
use laravel::prelude::*;
use laravel::model::{create, update};
use serde_json::json;
use laravel::http::HeaderMap;
use crate::http::requests::cart::{AddToCartInput, UpdateCartInput, RemoveFromCartInput};
use crate::models::{Cart, Product};

// Хелпер для получения session_id из заголовка (для GET запросов)
fn get_session_id(headers: &HeaderMap) -> Result<String, laravel::Error> {
    headers
        .get("x-session-id")
        .and_then(|v| v.to_str().ok())
        .map(String::from)
        .ok_or_else(|| laravel::abort(401).into())
}

pub async fn index(
    headers: HeaderMap,
) -> laravel::Result<Json<serde_json::Value>> {
    let session_id = get_session_id(&headers)?;

    let cart_items = Cart::query()
        .filter(Cart::session_id.eq(session_id.clone()))
        .with(Cart::product)
        .get()
        .await?;

    let cart_count: i64 = cart_items.iter().map(|c| c.quantity).sum();

    Ok(Json(json!({
        "success": true,
        "cart": cart_items,
        "cartCount": cart_count
    })))
}

pub async fn add_to_cart(
    product: Product,
    Valid(input): Valid<AddToCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let existing_cart = Cart::query()
        .filter(Cart::session_id.eq(input.session_id.clone()) & Cart::product_id.eq(product.id))
        .first()
        .await?;

    if let Some(mut cart_item) = existing_cart {
        let new_quantity = cart_item.quantity + input.quantity;
        let new_custom_fields = input.custom_fields.or(cart_item.custom_fields.clone());
        update!(cart_item {
            quantity: new_quantity,
            custom_fields: new_custom_fields,
        }).await?;
    } else {
        create!(Cart {
            user_id: None, // Пока это гостевая корзина
            session_id: Some(input.session_id.clone()),
            product_id: product.id,
            quantity: input.quantity,
            custom_fields: input.custom_fields,
        }).await?;
    }

    let cart_count = Cart::query()
        .filter(Cart::session_id.eq(input.session_id))
        .sum::<i64>(Cart::quantity)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар успешно добавлен в корзину",
        "cartCount": cart_count
    })))
}

pub async fn update_cart(
    product: Product,
    Valid(input): Valid<UpdateCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let mut cart_item = Cart::query()
        .filter(Cart::session_id.eq(input.session_id.clone()) & Cart::product_id.eq(product.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    update!(cart_item {
        quantity: input.quantity
    }).await?;

    Ok(Json(json!({
        "success": true,
        "message": "Количество товара успешно обновлено"
    })))
}

pub async fn remove_from_cart(
    product: Product,
    Valid(input): Valid<RemoveFromCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    let cart_item = Cart::query()
        .filter(Cart::session_id.eq(input.session_id.clone()) & Cart::product_id.eq(product.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    cart_item.delete().await?;

    Ok(Json(json!({
        "success": true,
        "message": "Товар успешно удален из корзины"
    })))
}*/