use laravel::event::{Event, listener};
use laravel::notification;

use crate::events::{MessagePosted, UnreadCountsChanged};
use crate::models::{Channel, User, Workspace};
use crate::notifications::Mentioned;
use crate::unread;

#[listener]
pub async fn refresh_unread_counts(event: Event<MessagePosted>) -> laravel::Result<()> {
    let channel = Channel::find_or_fail(event.message.channel_id).await?;
    let workspace = Workspace::find_or_fail(channel.workspace_id).await?;

    let members = unread::forget(&workspace).await?;
    for user_id in members.into_iter().filter(|id| *id != event.message.user_id) {
        UnreadCountsChanged { user_id }.dispatch().await?;
    }

    Ok(())
}

#[listener(queued, tries = 3)]
pub async fn notify_mentions(event: Event<MessagePosted>) -> laravel::Result<()> {
    let message = &event.message;
    let handles = message.mentions();
    if handles.is_empty() {
        tracing::debug!(message.id = message.id, "No mentions to notify");
        return Ok(());
    }

    let channel = Channel::find_or_fail(message.channel_id).await?;
    let workspace = Workspace::find_or_fail(channel.workspace_id).await?;
    let author = User::find_or_fail(message.user_id).await?;
    let mentioned: Vec<User> = workspace
        .members()
        .query()
        .get()
        .await?
        .into_iter()
        .filter(|member| member.id != author.id && member.mention_emails && handles.contains(&member.handle()))
        .collect();

    if mentioned.is_empty() {
        tracing::debug!(
            message.id = message.id,
            ?handles,
            "Mentions matched no other member who wants emails"
        );
        return Ok(());
    }

    let notice = Mentioned::new(&author, &workspace, &channel, message)?;
    notification::to(&mentioned).send(notice).await?;
    tracing::info!(
        message.id = message.id,
        handles = handles.len(),
        notified = mentioned.len(),
        "Mention notifications sent"
    );

    Ok(())
}
