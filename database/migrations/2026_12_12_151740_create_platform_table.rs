use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("platforms", |table| {
            table.id();
            table.string("name");
            table.string("description").nullable();
            table.string("image").nullable();
            table.timestamps();
        })
        .await
}