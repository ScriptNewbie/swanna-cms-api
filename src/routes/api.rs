use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::SanctumTokens;
use crate::http::handlers::api::{app_version, custom_button, news, report_old, user};
use crate::http::handlers::{announcements, files};

pub fn routes(route: &mut Router) {
    route
        .get("/user", user::show)
        .middleware(Authenticate::via::<SanctumTokens>());

    route.get("/news", news::index);
    route.get("/report-old", report_old::store);
    route.get("/custom-button", custom_button::show);
    route.get("/app-version", app_version::show);

    route.get("/files/{name}", files::show);
    route.get("/ogloszenia/{filename}", announcements::show);
}
