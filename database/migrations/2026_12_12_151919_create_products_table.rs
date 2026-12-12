use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("product_type_id").nullable().constrained().null_on_delete();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.foreign_id("platform_id").nullable().constrained().null_on_delete();
            table.string("name");
            table.integer("price"); // Цена в копейках (i64)
            table.string("description").nullable();
            table.string("image").nullable();
            table.timestamps();
        })
        .await
}