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

        self.mailer
            .send_raw(&envelope, &email.to_mime().await?)
            .await
            .with_context(|| format!("the SMTP server refused email `{}`", email.id()))?;

        Ok(SentMessage::new(email.id()))
    }
}
