use laravel::notification;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::http::handlers::workspaces::channels;
use crate::mail::UnreadLine;
use crate::models::{Channel, User, Workspace};
use crate::notifications::UnreadDigest;
use crate::unread;

/// Emails every verified member a summary of the channels with messages they haven't read.
#[derive(Queueable)]
pub struct SendUnreadDigests;

#[job(tries = 1)]
impl SendUnreadDigests {
    pub async fn handle(self) -> laravel::Result<()> {
        let users = User::query()
            .filter(User::email_verified_at.is_not_null())
            .order_by(User::id)
            .get()
            .await?;

        // One member's failure shouldn't cost everyone after them their digest.
        for user in users {
            if let Err(error) = send_digest(&user).await {
                laravel::report(error);
            }
        }

        Ok(())
    }
}

async fn send_digest(user: &User) -> laravel::Result<()> {
    let lines = unread_lines(user)
        .await
        .with_context(|| format!("the unread digest for user `{}` can't be built", user.id))?;
    if lines.is_empty() {
        return Ok(());
    }

    notification::to(user)
        .send(UnreadDigest { lines })
        .await
        .with_context(|| format!("the unread digest for user `{}` can't be sent", user.id))
}

async fn unread_lines(user: &User) -> laravel::Result<Vec<UnreadLine>> {
    let mut lines = Vec::new();

    for workspace in user.workspaces().query().order_by(Workspace::name).get().await? {
        let counts = unread::counts(user, &workspace).await?;
        if counts.is_empty() {
            continue;
        }

        let channels = workspace
            .channels()
            .filter(Channel::id.is_in(counts.keys().copied()))
            .order_by(Channel::name)
            .get()
            .await?;
        for channel in channels {
            lines.push(UnreadLine {
                workspace: workspace.name.clone(),
                url: route!(channels::show, &workspace, &channel)?,
                unread: counts.get(&channel.id).copied().unwrap_or_default(),
                channel: channel.name,
            });
        }
    }

    Ok(lines)
}
