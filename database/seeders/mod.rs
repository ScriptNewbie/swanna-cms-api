use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
        admin: Role::SuperAdmin as i32,
    })
    .await?;

    Ok(())
}
