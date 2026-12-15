use laravel::prelude::*;
use laravel::model::{create, update};
use crate::models::{Cart, Product, User};

pub enum CartOwner {
    User(User),
    Guest(String), // session_id
}

pub struct CartService;

impl CartService {
    // Получить корзину владельца
    pub async fn get_cart(owner: &CartOwner) -> laravel::Result<Vec<Cart>> {
        match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)))
                    .get()
                    .await
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())))
                    .get()
                    .await
            }
        }
    }

    // Добавить товар в корзину
    pub async fn add_to_cart(
        owner: &CartOwner,
        product: &Product,
        quantity: i64,
        custom_fields: Option<serde_json::Value>,
    ) -> laravel::Result<Cart> {
        let existing = match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product.id))
                    .first()
                    .await?
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())) & Cart::product_id.eq(product.id))
                    .first()
                    .await?
            }
        };

        if let Some(mut cart_item) = existing {
            update!(cart_item {
                quantity: cart_item.quantity + quantity,
                custom_fields: custom_fields.or(cart_item.custom_fields.clone()),
            }).await?;
            Ok(cart_item)
        } else {
            let (user_id, session_id) = match owner {
                CartOwner::User(user) => (Some(user.id), None),
                CartOwner::Guest(sid) => (None, Some(sid.clone())),
            };

            create!(Cart {
                user_id,
                session_id,
                product_id: product.id,
                quantity,
                custom_fields,
            }).await
        }
    }

    // Обновить количество товара
    pub async fn update_cart_item(
        owner: &CartOwner,
        product_id: u64,
        quantity: i64,
    ) -> laravel::Result<Cart> {
        let mut cart_item = match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product_id))
                    .first()
                    .await?
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())) & Cart::product_id.eq(product_id))
                    .first()
                    .await?
            }
        }
        .ok_or_else(|| laravel::abort(404))?;

        update!(cart_item { quantity }).await?;
        Ok(cart_item)
    }

    // Удалить товар из корзины
    pub async fn remove_from_cart(
        owner: &CartOwner,
        product_id: u64,
    ) -> laravel::Result<()> {
        let cart_item = match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)) & Cart::product_id.eq(product_id))
                    .first()
                    .await?
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())) & Cart::product_id.eq(product_id))
                    .first()
                    .await?
            }
        }
        .ok_or_else(|| laravel::abort(404))?;

        cart_item.delete().await?;
        Ok(())
    }

    // Получить общее количество товаров
    pub async fn get_cart_count(owner: &CartOwner) -> laravel::Result<i64> {
        let count = match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)))
                    .sum::<i64>(Cart::quantity)
                    .await?
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())))
                    .sum::<i64>(Cart::quantity)
                    .await?
            }
        };
        Ok(count.unwrap_or(0))
    }

    // Очистить корзину
    pub async fn clear_cart(owner: &CartOwner) -> laravel::Result<()> {
        match owner {
            CartOwner::User(user) => {
                Cart::query()
                    .filter(Cart::user_id.eq(Some(user.id)))
                    .delete()
                    .await?;
            }
            CartOwner::Guest(session_id) => {
                Cart::query()
                    .filter(Cart::session_id.eq(Some(session_id.clone())))
                    .delete()
                    .await?;
            }
        }
        Ok(())
    }
}