//! Sends real email through the `lettre` mailer to a local SMTP catcher. Opt-in, because it needs
//! one running, such as Mailpit:
//!
//! ```sh
//! docker run -d -p 1025:1025 -p 8025:8025 axllent/mailpit
//! SMTP_TEST_PORT=1025 MAILPIT_API=http://127.0.0.1:8025 cargo test --test lettre_transport
//! ```

use laravel::http::client;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;
use serde_json::Value;

fn smtp_port() -> Option<String> {
    std::env::var("SMTP_TEST_PORT").ok()
}

fn mailpit_api() -> String {
    std::env::var("MAILPIT_API").unwrap_or_else(|_| "http://127.0.0.1:8025".to_owned())
}

fn app_with_lettre() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("MAIL_MAILER", "lettre"),
            ("MAIL_HOST", "127.0.0.1"),
            ("MAIL_PORT", &smtp_port().unwrap_or_else(|| "1025".to_owned())),
            ("MAIL_USERNAME", ""),
            ("MAIL_PASSWORD", ""),
            ("MAIL_ENCRYPTION", ""),
            ("MAIL_FROM_ADDRESS", "cms@example.com"),
            ("MAIL_FROM_NAME", "Swanna CMS"),
        ])
        .create()
}

#[laravel::test(app = app_with_lettre)]
async fn delivers_email_over_smtp() -> laravel::Result<()> {
    if smtp_port().is_none() {
        eprintln!("skipped: set SMTP_TEST_PORT to run against a local SMTP catcher");
        return Ok(());
    }

    let subject = format!("Zaaktualizuj ogłoszenia {}", laravel::str::random(8));

    mail::to(("admin@example.com", "Ksiądz Admin"))
        .cc("office@example.com")
        .send(
            Message::new()
                .subject(&subject)
                .text("Plain body, zażółć gęślą jaźń")
                .html("<p>HTML body</p>"),
        )
        .await?;

    let search: Value = client::get(format!("{}/api/v1/search", mailpit_api()))
        .query([("query", format!("subject:\"{subject}\""))])
        .ensure_successful()
        .await?
        .json()?;
    let summary = &search["messages"][0];

    assert_eq!(summary["Subject"], subject.as_str());
    assert_eq!(summary["From"]["Address"], "cms@example.com");
    assert_eq!(summary["From"]["Name"], "Swanna CMS");
    assert_eq!(summary["To"][0]["Address"], "admin@example.com");
    assert_eq!(summary["To"][0]["Name"], "Ksiądz Admin");
    assert_eq!(summary["Cc"][0]["Address"], "office@example.com");

    let id = summary["ID"].as_str().unwrap_or_default();
    let message: Value = client::get(format!("{}/api/v1/message/{id}", mailpit_api()))
        .ensure_successful()
        .await?
        .json()?;

    assert!(
        message["Text"]
            .as_str()
            .unwrap_or_default()
            .contains("zażółć gęślą jaźń")
    );
    assert!(
        message["HTML"]
            .as_str()
            .unwrap_or_default()
            .contains("<p>HTML body</p>")
    );

    Ok(())
}
