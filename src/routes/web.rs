use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::auth::{password, password_resets, registration, sessions};
use crate::http::handlers::{
    announcements, app_config, custom_button, dashboard, files, home, legacy, news, privacy, profile, user_roles, users,
};
use crate::http::middleware::{require_admin, require_super_admin};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/privacy", privacy::show);
    route.get("/old", legacy::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route.post("/register", registration::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/forgot-password", password_resets::create);
        route.post("/forgot-password", password_resets::store);
        route.get("/reset-password/{token}", password_resets::edit);
        route.post("/reset-password", password_resets::update);
    });

    // TODO(auth): the Breeze email verification (/verify-email, /email/verification-notification)
    // and password confirmation (/confirm-password) routes were dropped. Verification was never
    // enforced and nothing required a confirmed password. Their pages (Auth/VerifyEmail.tsx and
    // Auth/ConfirmPassword.tsx) were removed too; recover them from git history if needed.
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/profile", profile::edit);
        route.patch("/profile", profile::update);
        route.delete("/profile", profile::destroy);
        route.put("/password", password::update);
        route.post("/logout", sessions::destroy);
    });

    route.middleware((Authenticate, require_admin)).group(|route| {
        route.get("/news", news::index);
        route.post("/news", news::store);
        route.get("/news/{news}", news::edit);
        route.put("/news/{news}", news::update);
        route.delete("/news/{news}", news::destroy);

        route.get("/upload-files", files::index);
        route.post("/upload-files", files::store);
        route.delete("/upload-files/{name}", files::destroy);

        route.get("/announcements", announcements::index);
        route.post("/announcements", announcements::store);
        route.post("/announcements/next", announcements::store_next);
        route.put("/announcements/next-as-current", announcements::promote_next);
        route.put("/announcements/custom-button", custom_button::update);
    });

    route.middleware((Authenticate, require_super_admin)).group(|route| {
        route.get("/users", users::index);
        route.delete("/users/{user}", users::destroy);
        route.patch("/users/super-admin/{user}", user_roles::make_super_admin);
        route.patch("/users/admin/{user}", user_roles::make_admin);
        route.patch("/users/demote/{user}", user_roles::demote);

        route.get("/app-config", app_config::index);
        route.put("/app-config", app_config::update);
    });

    route.fallback(async || laravel::abort(404));
}
