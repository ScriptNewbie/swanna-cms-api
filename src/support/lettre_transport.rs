//! A custom mail transport that delivers over SMTP with the `lettre` crate.
//!
//! TODO(mail): Laravel Rust 0.1.4 only ships `resend`, `ses` and `log` mailers. The mailer is deliberately
//! named `lettre` rather than `smtp`, so if Laravel Rust adds an official SMTP transport, switch
//! `MAIL_MAILER` to it and delete this module and its registration in src/app.rs.

use laravel::config::Section;
use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// SMTP settings, read from the same variables the PHP app's `smtp` mailer used.
#[derive(Debug, Clone, Section)]
pub struct SmtpConfig {
    #[env("MAIL_HOST", default = "127.0.0.1")]
    pub host: String,
    #[env("MAIL_PORT", default = 2525)]
    pub port: u16,
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
    /// `ssl` (or `smtps`) for implicit TLS. Anything else upgrades with STARTTLS when the server
    /// offers it, as Symfony Mailer did for the PHP app.
    #[env("MAIL_ENCRYPTION")]
    pub encryption: Option<String>,
}

impl SmtpConfig {
    fn uses_implicit_tls(&self) -> bool {
        self.port == 465
            || self
                .encryption
                .as_deref()
                .is_some_and(|encryption| matches!(encryption.to_ascii_lowercase().as_str(), "ssl" | "smtps"))
    }
}

pub struct LettreTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl LettreTransport {
    pub fn new(config: &SmtpConfig) -> laravel::Result<Self> {
        let tls = TlsParameters::new(config.host.clone())?;
        let tls = if config.uses_implicit_tls() {
            Tls::Wrapper(tls)
        } else {
            Tls::Opportunistic(tls)
        };

        let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
            .port(config.port)
            .tls(tls);

        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            builder = builder.credentials(Credentials::new(username.clone(), password.clone()));
        }

        Ok(Self {
            mailer: builder.build(),
        })
    }
}

impl Transport for LettreTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let message = message(email).await?;

        self.mailer.send(message).await?;

        Ok(SentMessage::new(email.id()))
    }
}

/// Converts Laravel's rendered email into a MIME message.
///
/// Custom headers (`Message::header`) and provider tags are not sent; nothing in the app uses
/// them.
pub async fn message(email: &Email) -> laravel::Result<Message> {
    let mut builder = Message::builder().from(mailbox(email.from())?).subject(email.subject());

    for address in email.to() {
        builder = builder.to(mailbox(address)?);
    }
    for address in email.cc() {
        builder = builder.cc(mailbox(address)?);
    }
    for address in email.bcc() {
        builder = builder.bcc(mailbox(address)?);
    }
    for address in email.reply_to() {
        builder = builder.reply_to(mailbox(address)?);
    }

    let body = match (email.text(), email.html()) {
        (Some(text), Some(html)) => MultiPart::alternative_plain_html(text.to_owned(), html.to_owned()),
        (None, Some(html)) => MultiPart::mixed().singlepart(SinglePart::html(html.to_owned())),
        (text, None) => MultiPart::mixed().singlepart(SinglePart::plain(text.unwrap_or_default().to_owned())),
    };

    if email.attachments().is_empty() {
        return Ok(builder.multipart(body)?);
    }

    let mut mixed = MultiPart::mixed().multipart(body);

    for attachment in email.attachments() {
        let content_type = ContentType::parse(attachment.mime_type())?;
        let contents = attachment.bytes().await?.to_vec();

        let part = match attachment.content_id() {
            Some(content_id) => Attachment::new_inline(content_id.to_owned()).body(contents, content_type),
            None => Attachment::new(attachment.file_name().to_owned()).body(contents, content_type),
        };

        mixed = mixed.singlepart(part);
    }

    Ok(builder.multipart(mixed)?)
}

fn mailbox(address: &Address) -> laravel::Result<Mailbox> {
    Ok(Mailbox::new(
        address.name().map(str::to_owned),
        address.email().parse()?,
    ))
}
