use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

pub async fn index() -> laravel::Result<Page> {
    let users = User::all().await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn destroy(user: User) -> laravel::Result<Redirect> {
    user.delete().await?;

    Ok(Redirect::back())
}
