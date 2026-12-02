// Laravel Sanctum's token table. The Rust app keeps reading it to authenticate `GET /api/user`
// (see src/http/guards.rs), so existing tokens keep working.
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.morphs("tokenable");
            table.string("name");
            table.string("token").length(64).unique();
            table.text("abilities").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
        })
        .await
}
