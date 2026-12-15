use laravel::prelude::*;
use laravel::http::header::HeaderMap;
use serde::Deserialize;
use serde_json::json;

use crate::http::helpers::cart_owner::extract_cart_owner;
use crate::http::requests::cart::{CartQuery, AddToCartInput, UpdateCartInput, RemoveFromCartInput};
use crate::models::Product;
use crate::services::cart::CartService;

use tracing::info;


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


    info!("📥 ЗАПРОС НА ДОБАВЛЕНИЕ В КОРЗИНУ:");
    info!("   - Product ID из URL: {}", product.id);
    info!("   - Product Name: {}", product.name);
    info!("   - Quantity из JSON: {}", input.quantity);
    info!("   - Session ID из JSON: {:?}", input.session_id);
    info!("   - Headers: {:?}", headers.get("authorization"));
    
    let owner = extract_cart_owner(&headers, query.session_id.or(input.session_id.clone()))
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

    let owner = extract_cart_owner(&headers, query.session_id.or(input.session_id.clone()))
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
    Valid(input): Valid<RemoveFromCartInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    info!("   - Session ID из JSON: {:?}", query.session_id);
    
    let owner = extract_cart_owner(&headers, query.session_id.or(input.session_id.clone()))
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

