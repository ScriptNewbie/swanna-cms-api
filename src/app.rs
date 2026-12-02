use laravel::config::mail::MailerConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::LimitUploads;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::services::announcements_archive;
use crate::support::lettre_transport::{LettreTransport, SmtpConfig};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            config.mail.add_mailer("lettre", MailerConfig::custom("lettre"));
        })
        .with_services(|app| {
            app.singleton_as(announcements_archive::resolve);

            app.mail().extend("lettre", async |app, _mailer| {
                LettreTransport::new(app.config().section::<SmtpConfig>())
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // The PHP deployment accepted uploads up to 30 MB (35 MB per request)...
            middleware.append(LimitUploads::megabytes(35));

            // The app runs behind a TLS-terminating reverse proxy (the PHP app forced https URLs in
            // production), so honour X-Forwarded-* to generate https URLs.
            // TODO(deploy): narrow "*" to the proxy's address. With "*", a client that can reach
            // the container directly could spoof its IP, which only the login throttle uses.
            middleware.trust_proxies(["*"]);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
