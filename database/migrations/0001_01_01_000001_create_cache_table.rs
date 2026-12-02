// The PHP app's database cache tables. The Rust app uses the `memory` cache store instead, and
// 2026_12_02_000000_drop_queue_and_cache_tables removes the tables from existing databases.
// This file stays (as a no-op) so its name keeps matching the PHP app's `migrations` table.
use laravel::db::AnyTransaction;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    Ok(())
}
