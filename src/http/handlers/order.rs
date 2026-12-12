// src/http/handlers/order.rs
use laravel::prelude::*;
use laravel::model::create;
use laravel::db;
use serde_json::{json, Value};

use crate::http::requests::order::CheckoutRequest;
use crate::models::{Cart, Order, OrderItem, Product, User};

pub async fn checkout(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CheckoutRequest>,
) -> laravel::Result<Json<Value>> {
    
    let new_order = db::transaction(async |_tx| {
        
        // 1. Получаем все товары корзины пользователя
        let all_cart_items = Cart::query()
            .filter(Cart::user_id.eq(Some(user.id)))
            .get()
            .await?;

        // Фильтруем в памяти только те, ID которых переданы в запросе
        let cart_items: Vec<_> = all_cart_items
            .into_iter()
            .filter(|item| input.selected_items.contains(&item.id))
            .collect();

        if cart_items.is_empty() {
            return Err(laravel::abort(400));
        }

        // 2. Проверяем наличие товаров и считаем итоговую сумму
        let mut total_amount: i64 = 0;
        let mut order_items_data = Vec::new();

        for cart_item in &cart_items {
            // Безопасно получаем продукт по ID, избегая проблем с извлечением из BelongsTo
            let product = Product::query()
                .filter(Product::id.eq(cart_item.product_id))
                .first()
                .await?
                .ok_or_else(|| laravel::abort(400))?;
            
            let quantity = cart_item.quantity;
            let subtotal = product.price * quantity; // i64 * i64
            total_amount += subtotal;

            order_items_data.push((
                product.id,
                product.name.clone(),
                product.price,
                quantity,
                subtotal,
                cart_item.custom_fields.clone(),
            ));
        }

        // 3. Генерируем уникальный номер заказа (используем timestamp + rand)
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        
        let random_part = rand::random::<u16>() % 10000;
        let order_number = format!("ORD-{}-{:04X}", timestamp / 1000, random_part);

        // 4. Создаем сам Заказ
        let order = create!(Order {
            order_number: order_number.clone(),
            user_id: user.id,
            total_amount,
            currency: "RUB".to_string(),
            status: "pending".to_string(),
            payment_method: input.payment_method.clone(),
            payment_status: "pending".to_string(),
            transaction_id: None,
            shipping_address: input.shipping_address.clone(),
            completed_at: None,
            cancelled_at: None,
        }).await?;

        // 5. Создаем позиции заказа (OrderItem)
        for (product_id, product_name, unit_price, quantity, subtotal, custom_fields) in order_items_data {
            create!(OrderItem {
                order_id: order.id,
                product_id,
                product_name,
                unit_price,
                quantity,
                subtotal,
                product_data: None,
                custom_fields,
            }).await?;
        }

        // 6. Очищаем корзину от купленных товаров (по одному, избегая in_list)
        for item in &cart_items {
            Cart::query()
                .filter(Cart::id.eq(item.id))
                .delete()
                .await?;
        }

        Ok::<_, laravel::Error>(order)
    })
    .await?; // Если здесь ошибка, транзакция автоматически откатывается

    Ok(Json(json!({
        "success": true,
        "message": "Заказ успешно оформлен",
        "order": {
            "id": new_order.id,
            "order_number": new_order.order_number,
            "total_amount": new_order.total_amount,
            "status": new_order.status,
        }
    })))
}