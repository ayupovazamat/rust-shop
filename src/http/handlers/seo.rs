// src/http/handlers/seo.rs
use laravel::prelude::*;
use serde_json::json;
use std::collections::HashMap;

use crate::models::Product;

// ============================================================================
// ГЛАВНАЯ СТРАНИЦА (SSR для SEO)
// ============================================================================
pub async fn home() -> laravel::Result<laravel::view::View> {
    let products = Product::query().get().await?;
    
    let mut view_data = HashMap::new();
    view_data.insert(
        "title".to_string(), 
        json!("Каталог цифровой валюты | Rust Shop")
    );
    view_data.insert(
        "description".to_string(), 
        json!("Лучшие предложения цифровой валюты с мгновенной доставкой.")
    );
    view_data.insert(
        "initial_state".to_string(), 
        json!({ 
            "products": products,
            "page_title": "Каталог цифровой валюты | Rust Shop",
            "page_description": "Лучшие предложения цифровой валюты с мгновенной доставкой."
        })
    );

    Ok(laravel::view("app", view_data))
}

// ============================================================================
// СТРАНИЦА ТОВАРА (SSR для SEO)
// Используем Route Model Binding: {product} автоматически загружается из БД
// ============================================================================
pub async fn product_detail(
    product: Product, // <-- Route Model Binding (автоматический 404, если не найден)
) -> laravel::Result<laravel::view::View> {
    let title = format!("{} | Rust Shop", product.name);
    let description = product.description.clone().unwrap_or_else(|| {
        format!("Купить {} по цене {} ₽. Мгновенная доставка.", product.name, product.price)
    });

    let mut view_data = HashMap::new();
    view_data.insert("title".to_string(), json!(title));
    view_data.insert("description".to_string(), json!(description));
    view_data.insert(
        "initial_state".to_string(), 
        json!({ 
            "product": product,
            "page_title": title,
            "page_description": description
        })
    );

    Ok(laravel::view("app", view_data))
}

// ============================================================================
// SITEMAP.XML (для поисковых роботов)
// ============================================================================
pub async fn sitemap() -> String {
    let products = Product::query().get().await.unwrap_or_default();
    
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>https://yourdomain.com/</loc>
    <changefreq>daily</changefreq>
    <priority>1.0</priority>
  </url>
  <url>
    <loc>https://yourdomain.com/catalog</loc>
    <changefreq>daily</changefreq>
    <priority>0.9</priority>
  </url>
"#);
    
    for product in products {
        xml.push_str(&format!(
            "  <url>\n    <loc>https://yourdomain.com/product/{}</loc>\n    <changefreq>weekly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            product.id
        ));
    }
    
    xml.push_str("</urlset>");
    
    xml
}

// ============================================================================
// ROBOTS.TXT
// ============================================================================
pub async fn robots() -> String {
    r#"User-agent: *
Allow: /
Disallow: /cart
Disallow: /checkout
Disallow: /dashboard

"#.to_string()
}