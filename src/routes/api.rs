use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::{cart, order, auth};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", auth::register);
    route.post("/login", auth::login);
    
    //route.post("/telegram/auth", telegram::auth);

    // Группа маршрутов, требующих авторизации
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.get("/cart", cart::index);
        route.post("/cart/add/{product}", cart::add_to_cart);
        route.put("/cart/update/{product}", cart::update_cart);
        route.delete("/cart/remove/{product}", cart::remove_from_cart);

        route.post("/checkout", order::checkout);
    });
}
