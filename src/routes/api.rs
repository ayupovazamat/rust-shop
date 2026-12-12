// src/routes/api.rs
use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::{cart, telegram, checkout}; // <-- Добавлены telegram и checkout

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Telegram Auth
    route.post("/telegram/auth", telegram::auth);

    // Cart (защищено middleware аутентификации)
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.get("/cart", cart::index);
        route.post("/cart/add/{product}", cart::add_to_cart);
        route.put("/cart/update/{product}", cart::update_cart);
        route.delete("/cart/remove/{product}", cart::remove_from_cart);
    });

    // Checkout (2FA) - доступны всем (guest), так как создают пользователя на лету
    route.post("/checkout/initiate", checkout::initiate);
    route.post("/checkout/verify", checkout::verify);
}