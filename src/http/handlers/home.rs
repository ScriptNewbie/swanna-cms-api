use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::{auth::sessions, dashboard, news};
use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect> {
    Ok(match auth.user().await? {
        Some(user) if user.is_admin() => redirect!(news::index),
        Some(_) => redirect!(dashboard::show),
        None => redirect!(sessions::create),
    })
}
