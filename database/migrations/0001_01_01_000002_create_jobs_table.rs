// The PHP app's queue tables. The app has no queued jobs, and the Rust app runs the `sync` queue
// driver, so 2026_12_02_000000_drop_queue_and_cache_tables removes them from existing databases.
// This file stays (as a no-op) so its name keeps matching the PHP app's `migrations` table.
use laravel::db::AnyTransaction;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    Ok(())
}
