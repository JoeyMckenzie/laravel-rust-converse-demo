use laravel::notification;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::http::handlers::workspaces::channels;
use crate::mail::UnreadLine;
use crate::models::{Channel, User, Workspace};
use crate::notifications::UnreadDigest;
use crate::unread;

/// Emails every verified member who wants the digest a summary of the channels with messages they haven't read.
#[derive(Queueable)]
pub struct SendUnreadDigests;

#[job(tries = 1)]
impl SendUnreadDigests {
    pub async fn handle(self) -> laravel::Result<()> {
        let users = User::query()
            .filter(User::email_verified_at.is_not_null() & User::digest_emails.eq(true))
            .order_by(User::id)
            .get()
            .await?;

        let (mut sent, mut failed) = (0, 0);
        // One member's failure shouldn't cost everyone after them their digest.
        for user in &users {
            match send_digest(user).await {
                Ok(true) => sent += 1,
                Ok(false) => {}
                Err(error) => {
                    failed += 1;
                    laravel::report(error);
                }
            }
        }
        tracing::info!(users = users.len(), sent, failed, "Unread digests sent");

        Ok(())
    }
}

/// Sends `user` their digest, returning whether they had anything unread to send.
#[tracing::instrument(skip_all, fields(user.id = user.id))]
async fn send_digest(user: &User) -> laravel::Result<bool> {
    let lines = unread_lines(user)
        .await
        .with_context(|| format!("the unread digest for user `{}` can't be built", user.id))?;
    if lines.is_empty() {
        tracing::debug!("Nothing unread, skipping the digest");
        return Ok(false);
    }

    let digest = UnreadDigest { lines };
    let (channels, unread) = (digest.lines.len(), digest.total());
    notification::to(user)
        .send(digest)
        .await
        .with_context(|| format!("the unread digest for user `{}` can't be sent", user.id))?;
    tracing::debug!(channels, unread, "Digest sent");

    Ok(true)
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
