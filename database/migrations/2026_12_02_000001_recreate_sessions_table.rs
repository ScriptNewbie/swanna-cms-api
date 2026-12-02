// The PHP app's `sessions` table stores `last_activity` as a UNIX integer, while Laravel Rust
// expects a timestamp. PHP sessions can't be read by the Rust app anyway, so start over: every
// user is logged out once when this deploys.
use laravel::db::AnyConnection;

pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    db.schema().drop_if_exists("sessions").await?;

    db.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
