use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news", |table| {
            table.id();
            table.string("title").length(255);
            table.date_time("publicationDate").use_current();
            table.string("author").length(50);
            table.text("content");
        })
        .await
}
