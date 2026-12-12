use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("platform_fields", |table| {
            table.id();
            table.foreign_id("platform_id").constrained().cascade_on_delete();
            table.string("field_name");
            table.string("field_label");
            table.string("field_type");
            table.string("validation").nullable();
            table.string("field_image").nullable();
            table.json("options").nullable();
            table.timestamps();
        })
        .await
}