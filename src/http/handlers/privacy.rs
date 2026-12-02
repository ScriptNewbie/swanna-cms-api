use laravel::prelude::*;
use laravel::view::View;

/// Public privacy policy, required by the Google OAuth consent screen.
pub async fn show() -> View {
    let app_name = laravel::config().app.name.clone();

    view("privacy", data! { app_name })
}
