// src/http/handlers/checkout.rs
use laravel::prelude::*;
use laravel::model::{create, update};
use laravel::db;
use laravel::cache;
use laravel::time::ToSpan;
use serde_json::{json, Value};

use crate::http::requests::checkout::{CheckoutInitiateRequest, CheckoutVerifyRequest};
use crate::models::{Cart, Order, OrderItem, Product, User};

// ЭТАП 1: Проверка корзины, создание/поиск пользователя и отправка кода
pub async fn initiate(
    Valid(input): Valid<CheckoutInitiateRequest>,
) -> laravel::Result<Json<Value>> {
    
    let is_email = input.contact.contains('@');
    
    // 1. Ищем или создаем пользователя
    let mut user = if is_email {
        User::query().filter(User::email.eq(Some(input.contact.clone()))).first().await?
    } else {
        User::query().filter(User::phone.eq(Some(input.contact.clone()))).first().await?
    };

    let user = if let Some(u) = user {
        u
    } else {
        let email = if is_email { Some(input.contact.clone()) } else { None };
        let phone = if !is_email { Some(input.contact.clone()) } else { None };
        
        create!(User {
            name: "Customer".to_string(),
            email,
            phone,
            avatar: None,
            password: None,
        }).await?
    };

    // 2. Генерируем 6-значный код (используем rand::random, чтобы избежать проблем с импортом thread_rng)
    let code = format!("{:06}", rand::random::<u32>() % 1000000);
    let cache_key = format!("checkout_2fa_{}", user.id);
    
    // Сохраняем в кэш на 5 минут
    cache::put(&cache_key, &code, 5.minutes()).await?;

    // ВНИМАНИЕ: Здесь должен быть вызов Job для отправки Email или Telegram сообщения.
    // Для отладки выводим код в логи:
    tracing::info!("🔐 2FA Code for user {} ({}): {}", user.id, input.contact, code);

    Ok(Json(json!({
        "success": true,
        "message": "Verification code sent to your contact",
        "user_id": user.id
    })))
}

// ЭТАП 2: Проверка кода, конвертация гостя в пользователя и создание заказа
pub async fn verify(
    Valid(input): Valid<CheckoutVerifyRequest>,
) -> laravel::Result<Json<Value>> {
    let db_user = User::query()
        .filter(User::id.eq(input.user_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let cache_key = format!("checkout_2fa_{}", db_user.id);
    let cached_code = cache::get::<String>(&cache_key).await?;
    
    if cached_code.as_deref() != Some(&input.code) {
        return Err(laravel::abort(422).into());
    }

    let token = format!("web_token_{}", db_user.id);

    let order = db::transaction(async |_tx| {
        // 1. МИГРАЦИЯ КОРЗИНЫ: Переносим товары гостя на пользователя
        if let Some(ref sid) = input.session_id {
            let guest_carts = Cart::query()
                .filter(Cart::session_id.eq(Some(sid.clone())))
                .filter(Cart::user_id.is_null())
                .get() // Убран аргумент tx
                .await?;

            for mut cart in guest_carts {
                // Проверяем, нет ли уже такого товара у пользователя
                let existing = Cart::query()
                    .filter(Cart::user_id.eq(Some(db_user.id)))
                    .filter(Cart::product_id.eq(cart.product_id))
                    .first() // Убран аргумент tx
                    .await?;

                if let Some(mut existing_cart) = existing {
                    existing_cart.quantity += cart.quantity;
                    update!(existing_cart { quantity: existing_cart.quantity }).await?; // Используем update! вместо save
                    cart.delete().await?; // Убран аргумент tx
                } else {
                    update!(cart { user_id: Some(db_user.id), session_id: None }).await?;
                }
            }
        }

        // 2. Получаем итоговую корзину пользователя
        let cart_items = Cart::query()
            .filter(Cart::user_id.eq(Some(db_user.id)))
            .get() // Убран аргумент tx
            .await?;

        if cart_items.is_empty() {
            return Err(laravel::abort(400).into()); // Исправлено: abort принимает 1 аргумент
        }

        let mut total_amount: i64 = 0;
        let mut order_items_data = Vec::new();

        for item in &cart_items {
            let product = Product::query()
                .filter(Product::id.eq(item.product_id))
                .first() // Убран аргумент tx
                .await?
                .ok_or_else(|| laravel::abort(404))?; // Исправлено: abort принимает 1 аргумент

            let subtotal = product.price * item.quantity;
            total_amount += subtotal;

            order_items_data.push((
                product.id,
                product.name.clone(),
                product.price,
                item.quantity,
                subtotal,
                item.custom_fields.clone(),
            ));
        }

        let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        let random_part = rand::random::<u32>() % 10000;
        let order_number = format!("ORD-{}-{:04X}", timestamp / 1000, random_part);

        let order = create!(Order {
            order_number: order_number.clone(),
            user_id: db_user.id,
            total_amount,
            currency: "RUB".to_string(),
            status: "pending_payment".to_string(),
            payment_method: input.payment_method.clone(),
            payment_status: "pending".to_string(),
            transaction_id: None,
            shipping_address: input.shipping_address.as_ref().map(|s| json!(s)),
            completed_at: None,
            cancelled_at: None,
        }).await?;

        for (prod_id, prod_name, unit_price, qty, subtotal, custom_fields) in order_items_data {
            create!(OrderItem {
                order_id: order.id,
                product_id: prod_id,
                product_name: prod_name,
                unit_price,
                quantity: qty,
                subtotal,
                product_data: None,
                custom_fields,
            }).await?;
        }

        // 3. Очистка корзины
        Cart::query().filter(Cart::user_id.eq(Some(db_user.id))).delete().await?; // Убран аргумент tx

        Ok::<_, laravel::Error>(order)
    }).await?;

    let _ = cache::forget(&cache_key).await;

    Ok(Json(json!({
        "success": true,
        "message": "Order created successfully",
        "token": token,
        "user": {
            "id": db_user.id,
            "name": db_user.name,
        },
        "order": {
            "id": order.id,
            "order_number": order.order_number,
            "total_amount": order.total_amount,
            "status": order.status
        }
    })))
}