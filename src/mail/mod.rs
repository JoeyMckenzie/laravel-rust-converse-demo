mod smtp;

pub use smtp::SmtpTransport;

use laravel::mail::Mailable;
use serde::Serialize;

#[derive(Mailable)]
#[mail(subject = "{author} mentioned you in #{channel}")]
pub struct MentionEmail {
    pub name: String,
    pub author: String,
    pub channel: String,
    pub workspace: String,
    pub body: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct UnreadLine {
    pub workspace: String,
    pub channel: String,
    pub unread: i64,
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "You have {total} unread messages in Converse")]
pub struct UnreadDigestEmail {
    pub name: String,
    pub total: i64,
    pub lines: Vec<UnreadLine>,
}

#[derive(Mailable)]
#[mail(subject = "{inviter} invited you to {workspace} on Converse")]
pub struct InvitationEmail {
    pub inviter: String,
    pub workspace: String,
    pub url: String,
    pub expires: String,
}

#[derive(Mailable)]
#[mail(subject = "Reminder: {inviter} invited you to {workspace} on Converse")]
pub struct InvitationReminderEmail {
    pub inviter: String,
    pub workspace: String,
    pub url: String,
    pub expires: String,
}
