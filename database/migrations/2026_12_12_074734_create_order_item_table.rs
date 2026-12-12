// database/migrations/2025_02_11_195944_create_order_items_table.rs
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            
            // Снимок данных товара на момент покупки (чтобы история не менялась при обновлении товара)
            table.string("product_name");
            table.integer("unit_price");      // Цена за единицу на момент покупки
            table.integer("quantity");
            table.integer("subtotal");        // unit_price * quantity
            
            table.json("product_data").nullable();    // Полный JSON-снимок товара
            table.json("custom_fields").nullable();   // Ввод пользователя (логин, сервер и т.д.)
            
            table.timestamps();
        })
        .await
}