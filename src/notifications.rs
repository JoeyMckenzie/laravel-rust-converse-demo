use laravel::mail::Mailable;
use laravel::notification;
use laravel::prelude::*;

use crate::http::handlers::workspaces::channels;
use crate::mail::{MentionEmail, UnreadDigestEmail, UnreadLine};
use crate::models::{Channel, Message, User, Workspace};

pub struct Mentioned {
    pub author: String,
    pub channel: String,
    pub workspace: String,
    pub body: String,
    pub url: String,
}

impl Mentioned {
    pub fn new(author: &User, workspace: &Workspace, channel: &Channel, message: &Message) -> laravel::Result<Self> {
        Ok(Self {
            author: author.name.clone(),
            channel: channel.name.clone(),
            workspace: workspace.name.clone(),
            body: message.body.clone(),
            url: route!(channels::show, workspace, channel)?,
        })
    }
}

#[notification]
impl Mentioned {
    fn mail(&self, user: &User) -> impl Mailable {
        MentionEmail {
            name: user.name.clone(),
            author: self.author.clone(),
            channel: self.channel.clone(),
            workspace: self.workspace.clone(),
            body: self.body.clone(),
            url: self.url.clone(),
        }
    }
}

pub struct UnreadDigest {
    pub lines: Vec<UnreadLine>,
}

impl UnreadDigest {
    #[must_use]
    pub fn total(&self) -> i64 {
        self.lines.iter().map(|line| line.unread).sum()
    }
}

#[notification]
impl UnreadDigest {
    fn mail(&self, user: &User) -> impl Mailable {
        UnreadDigestEmail {
            name: user.name.clone(),
            total: self.total(),
            lines: self.lines.clone(),
        }
    }
}
