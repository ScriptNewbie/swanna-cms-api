mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Lets admins and super admins through (the PHP app's `AdminMiddleware`).
#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !auth.user().await?.is_some_and(|user| user.is_admin()) {
        laravel::abort!(403, "Unauthorized action.");
    }

    Ok(next.run(request).await)
}

/// Lets only super admins through (the PHP app's `SuperAdminMiddleware`).
#[middleware]
pub async fn require_super_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !auth.user().await?.is_some_and(|user| user.is_super_admin()) {
        laravel::abort!(403, "Unauthorized action.");
    }

    Ok(next.run(request).await)
}
