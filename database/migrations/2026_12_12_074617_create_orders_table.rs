// database/migrations/2025_02_11_195943_create_orders_table.rs
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("order_number").unique(); // Уникальный номер заказа (например, ORD-240512-ABC123)
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("total_amount");         // Сумма в копейках (i64)
            table.string("currency").default("RUB");
            table.string("status").default("pending"); // pending, paid, cancelled
            table.string("payment_method").nullable();
            table.string("payment_status").default("pending"); // pending, success, failed
            table.string("transaction_id").nullable();
            table.json("shipping_address").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();
        })
        .await
}