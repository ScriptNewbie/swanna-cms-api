// Tables the PHP app created but the Rust app doesn't use: no queued jobs (the `sync` driver
// runs mail inline), the `memory` cache store, and password reset tokens, which Laravel Rust
// keeps in the cache.
use laravel::db::AnyConnection;

pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    for table in [
        "jobs",
        "job_batches",
        "failed_jobs",
        "cache",
        "cache_locks",
        "password_reset_tokens",
    ] {
        db.schema().drop_if_exists(table).await?;
    }

    Ok(())
}
