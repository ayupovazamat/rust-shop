// src/http/handlers/product.rs
use laravel::prelude::*;
use serde_json::json;
use crate::models::Product;

// GET /api/products
pub async fn index() -> laravel::Result<Json<serde_json::Value>> {
    let products = Product::query().get().await?;
    
    Ok(Json(json!({
        "success": true,
        "products": products
    })))
}

// GET /api/products/{product}
pub async fn show(product: Product) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(json!({
        "success": true,
        "product": product
    })))
}