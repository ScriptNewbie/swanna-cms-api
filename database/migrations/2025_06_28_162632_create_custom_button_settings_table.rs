use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("custom_button_settings", |table| {
            table.id();
            table.boolean("enabled").default(false);
            table.string("name");
            table.string("url");
            table.timestamps();
        })
        .await
}
