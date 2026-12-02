use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_config", |table| {
            table.id();
            table.string("version");
        })
        .await?;

    tx.query("INSERT INTO app_config (version) VALUES ('1.0.0')").statement().await?;

    Ok(())
}
