use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Role, User};

pub async fn make_super_admin(user: User) -> laravel::Result<Redirect> {
    assign(user, Role::SuperAdmin).await
}

pub async fn make_admin(user: User) -> laravel::Result<Redirect> {
    assign(user, Role::Admin).await
}

pub async fn demote(user: User) -> laravel::Result<Redirect> {
    assign(user, Role::User).await
}

async fn assign(mut user: User, role: Role) -> laravel::Result<Redirect> {
    update!(user { admin: role as i32 }).await?;

    Ok(Redirect::back())
}
