use laravel::config::Section;
use laravel::db;
use laravel::mail::{self, Message};
use laravel::prelude::*;

use crate::config::services::Reports;

/// How often visitors may ask for the announcements to be updated.
const COOLDOWN_SECONDS: i64 = 3600;

#[laravel::query]
pub struct Report {
    what: Option<String>,
}

/// Lets visitors of the old website report outdated announcements by email, at most once an
/// hour. Responses are plain text shown by the old site.
pub async fn store(reports: Section<Reports>, Query(report): Query<Report>) -> laravel::Result<Response> {
    // Only a known value is accepted, to keep crawlers from sending email...
    if report.what.as_deref() != Some("ogloszenia") {
        return Ok(text(StatusCode::NOT_FOUND, "Not found"));
    }

    let Some(last) = db::query!("SELECT last FROM mail").scalar::<i64>().await? else {
        return Ok(text(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Wystąpił błąd! Spróbuj później!",
        ));
    };

    let now = laravel::now().timestamp().as_second();
    let next = last + COOLDOWN_SECONDS;

    if now <= next {
        let minutes = (next - now + 59) / 60;

        return Ok(text(
            StatusCode::OK,
            format!(
                "Ktoś niedawno wysłał zgłoszenie! Następne zgłoszenie może zostać wysłane za {minutes} {}",
                minutes_suffix(minutes)
            ),
        ));
    }

    // TODO(mail): this goes through the default mailer, which is `log` until a provider is
    // configured. Laravel Rust ships Resend and SES transports; SMTP isn't built in.
    mail::to(reports.recipient.as_str())
        .send(
            Message::new()
                .subject("Zaaktualizuj ogłoszenia na stronie!")
                .text("Zaaktualizuj ogłoszenia na stronie!"),
        )
        .await?;

    db::query!("UPDATE mail SET last = {now}").update().await?;

    Ok(text(StatusCode::OK, "Dziękujemy za wysłanie zgłoszenia!"))
}

fn text(status: StatusCode, body: impl Into<String>) -> Response {
    body.into()
        .with_status(status)
        .with_header("content-type", "text/plain; charset=utf-8")
}

/// Polish plural of "minute" for the cooldown message.
fn minutes_suffix(minutes: i64) -> &'static str {
    if minutes == 1 {
        return "minutę!";
    }

    if !(10..=20).contains(&minutes) && matches!(minutes % 10, 2..=4) {
        return "minuty!";
    }

    "minut!"
}
