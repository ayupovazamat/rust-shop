use laravel::db::seeder;
use laravel::model::create;
use serde_json::json;

use crate::models::{Category, ProductType, Platform, PlatformField, Product, User};

/// Главный сидер, который запускается по умолчанию
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // 1. Тестовый пользователь
    create!(User::factory() {
        id: 1,
        name: "Test User",
        email: "test@example.com",
        phone: "79991335375",
        password: None,
    }).await?;

    // 2. Заполняем справочники
    seed_categories().await?;
    seed_product_types().await?;
    seed_platforms().await?;
    seed_platform_fields().await?;
    
    // 3. Заполняем товары
    seed_products().await?;

    println!("🎉 Все данные успешно засеяны!");
    Ok(())
}

async fn seed_categories() -> laravel::Result<()> {
    create!(Category {
        id: 1,
        name: "Pubg Mobile".to_string(),
        slug: "pubg-mobile".to_string(),
        description: Some("Пополнение Пабг Мобайл".to_string()),
    }).await?;

    create!(Category {
        id: 2,
        name: "Roblox".to_string(),
        slug: "roblox".to_string(),
        description: Some("Пополнение Robux".to_string()),
    }).await?;
    Ok(())
}

async fn seed_product_types() -> laravel::Result<()> {
    create!(ProductType {
        id: 1,
        name: "Подписки".to_string(),
        slug: "subscription".to_string(),
    }).await?;

    create!(ProductType {
        id: 2,
        name: "Игровая валюта".to_string(),
        slug: "game-currency".to_string(),
    }).await?;
    Ok(())
}

async fn seed_platforms() -> laravel::Result<()> {
    let platforms = vec![
        (1, "PUBG Mobile", "Онлайн-игра в жанре королевской битвы.", "/images/shop/pubg.png"),
        (2, "Roblox", "Roblox — игровая онлайн-платформа.", "/images/shop/roblox1.jpg"),
        (3, "Free Fire", "Garena Free Fire — мобильная многопользовательская онлайн-игра.", "/images/shop/freefire.png"),
        (4, "Mobile Legends", "Mobile Legends: Bang Bang.", ""),
        (5, "Brawl Stars", "Brawl Stars — игра для мобильных устройств.", ""),
        (6, "AppStore & iTunes", "Подарочные карты Apple Store и iTunes.", "/images/shop/apple.png"),
        (7, "Google Play", "Подарочные карты пополнения Google Play.", "/images/shop/google.png"),
        (8, "PS Store", "Стриминговый сервис для фильмов и сериалов.", "/images/shop/ps-store.png"),
    ];

    for (id, name, desc, img) in platforms {
        create!(Platform {
            id,
            name: name.to_string(),
            description: Some(desc.to_string()),
            image: if img.is_empty() { None } else { Some(img.to_string()) },
        }).await?;
    }
    Ok(())
}

async fn seed_platform_fields() -> laravel::Result<()> {
    create!(PlatformField {
        id: 1,
        platform_id: 2,
        field_name: "email".to_string(),
        field_label: "Email".to_string(),
        field_type: "email".to_string(),
        validation: Some("required|email".to_string()),
        field_image: None,
        options: None,
    }).await?;

    create!(PlatformField {
        id: 2,
        platform_id: 2,
        field_name: "nickname".to_string(),
        field_label: "Введите никнейм Роблокс".to_string(),
        field_type: "text".to_string(),
        validation: Some("required|min:3|max:20".to_string()),
        field_image: None,
        options: None,
    }).await?;
    Ok(())
}

async fn seed_products() -> laravel::Result<()> {
    // Формат: (id, user_id, product_type_id, category_id, platform_id, name, price, desc, img)
    let products = vec![
        (1, 1, 1, 1, 1, "60 UC", 10000, "Внутриигровая валюта для PUBG Mobile.", "/images/shop/pubg/60uc.png"),
        (2, 1, 1, 1, 1, "325 UC", 32500, "Внутриигровая валюта для PUBG Mobile.", "/images/shop/pubg/325uc.png"),
        (3, 1, 1, 1, 1, "660 UC", 66000, "Внутриигровая валюта для PUBG Mobile.", "/images/shop/pubg/660uc.png"),
        (4, 1, 2, 2, 2, "100 Robux", 10000, "Внутриигровая валюта для Roblox.", "/images/shop/robux/100robux.png"),
        (5, 1, 2, 2, 2, "400 Robux", 40000, "Внутриигровая валюта для Roblox.", "/images/shop/robux/400robux.png"),
        (6, 1, 2, 2, 2, "1000 Robux", 100000, "Внутриигровая валюта для Roblox.", "/images/shop/robux/1000robux.png"),
        (7, 1, 1, 1, 3, "100+10 Diamonds", 10400, "Внутриигровая валюта для Free Fire.", "/images/shop/freefire/100diamonds.png"),
        (8, 1, 1, 1, 3, "Weekly Pass", 17680, "Еженедельный пропуск для Free Fire.", "/images/shop/freefire/weeklypass.png"),
    ];

    for (id, user_id, product_type_id, category_id, platform_id, name, price, desc, img) in products {
        create!(Product {
            id,
            user_id: Some(user_id),
            product_type_id: Some(product_type_id),
            category_id: Some(category_id),
            platform_id: Some(platform_id),
            name: name.to_string(),
            price,
            description: Some(desc.to_string()),
            image: Some(img.to_string()),
        }).await?;
    }
    Ok(())
}