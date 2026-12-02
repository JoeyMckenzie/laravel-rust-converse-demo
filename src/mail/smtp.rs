use laravel::ErrorContext;
use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

use crate::config::smtp::Smtp;

/// Delivers mail to an SMTP server without TLS or auth, such as Mailpit during development.
///
/// Laravel renders the email to MIME; this transport only hands it over with its envelope.
pub struct SmtpTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    #[must_use]
    pub fn new(smtp: &Smtp) -> Self {
        let mailer = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.host)
            .port(smtp.port)
            .build();

        Self { mailer }
    }
}

fn envelope_address(address: &Address) -> laravel::Result<lettre::Address> {
    Ok(address.email().parse()?)
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let recipients = email
            .to()
            .iter()
            .chain(email.cc())
            .chain(email.bcc())
            .map(envelope_address)
            .collect::<laravel::Result<Vec<_>>>()?;
        let envelope = Envelope::new(Some(envelope_address(email.from())?), recipients)?;

        let mime = email.to_mime().await?;
        let response = self
            .mailer
            .send_raw(&envelope, &mime)
            .await
            .with_context(|| format!("the SMTP server refused email `{}`", email.id()))?;
        tracing::debug!(
            email.id = %email.id(),
            recipients = envelope.to().len(),
            bytes = mime.len(),
            smtp.code = %response.code(),
            "Email handed to the SMTP server"
        );

        Ok(SentMessage::new(email.id()))
    }
}
