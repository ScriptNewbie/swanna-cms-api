// Holds a single row: the UNIX time `/api/report-old` last sent its email.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mail", |table| {
            table.big_integer("last").primary().default(0);
        })
        .await?;

    tx.query("INSERT INTO mail (last) VALUES (0)").statement().await?;

    Ok(())
}
