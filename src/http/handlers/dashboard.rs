use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::news;
use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> Response {
    if user.is_admin() {
        return redirect!(news::index).into_response();
    }

    inertia::render("Dashboard", ()).into_response()
}
