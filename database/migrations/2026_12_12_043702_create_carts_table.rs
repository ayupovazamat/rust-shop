// database/migrations/2026_12_12_043702_create_carts_table.rs
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("carts", |table| {
            table.id();
            // ИСПРАВЛЕНО: порядок методов и убран аргумент "users"
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.string("session_id").nullable().index(); 
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("quantity").default(1);
            table.json("custom_fields").nullable(); 
            table.timestamps();
        })
        .await
}