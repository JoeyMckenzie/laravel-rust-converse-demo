pub mod reactions;

use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::pagination::CursorPaginator;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::{broadcast, db, inertia, storage};

use crate::events::{MessageCreated, MessageDeleted, MessagePosted, MessageUpdated};
use crate::http::handlers::workspaces::channels;
use crate::jobs::GenerateThumbnail;
use crate::models::{Channel, Message, MessagePolicy, User, Workspace, WorkspacePolicy};
use crate::unread;

#[laravel::input]
#[validate(authorize(WorkspacePolicy::view, route("workspace")))]
pub struct NewMessage {
    #[validate(required_without(files), max_length(4000))]
    body: Option<String>,
    #[serde(default)]
    #[validate(max_items(5), file, max_kilobytes(10_240))]
    files: Vec<UploadedFile>,
}

#[laravel::input]
#[validate(authorize(MessagePolicy::update, route("message")))]
pub struct MessageEdit {
    #[validate(required, max_length(4000))]
    body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    workspace: Workspace,
    channel: Channel,
    Valid(form): Valid<NewMessage>,
) -> laravel::Result<Redirect> {
    // Uploads cost storage, so they get a tighter limit than posting; only this handler knows a post carries files.
    if !form.files.is_empty() {
        rate_limit::attempt(&format!("uploads:{}", user.id), Limit::per_minute(10)).await??;
    }

    let mut uploads = Vec::with_capacity(form.files.len());
    for file in &form.files {
        let path = file.store(format!("attachments/{}", channel.id)).await?;
        tracing::debug!(
            %path,
            bytes = file.size(),
            content_type = file.content_type(),
            "Attachment uploaded to storage"
        );
        uploads.push((file, path));
    }

    db::transaction(async |_| {
        let mut message = create!(channel.messages() {
            user: &user,
            body: form.body.as_deref().unwrap_or_default(),
        })
        .await?;

        tracing::info!(
            message.id = message.id,
            attachments = uploads.len(),
            mentions = message.mentions().len(),
            "Message posted"
        );

        for (file, path) in &uploads {
            let attachment = create!(message.attachments() {
                name: file.client_name(),
                path,
                content_type: file.content_type(),
                size: i64::try_from(file.size())?,
            })
            .await?;

            if attachment.is_image() {
                tracing::debug!(attachment.id = attachment.id, "Queueing a thumbnail");
                GenerateThumbnail { attachment }.dispatch().await?;
            }
        }

        message
            .load((Message::user, Message::attachments, Message::reactions))
            .await?;
        broadcast::event(MessageCreated {
            channel_id: channel.id,
            message: message.clone(),
        })
        .to_others()
        .await?;
        MessagePosted { message }.dispatch().await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(channels::show, &workspace, &channel))
}

pub async fn update(mut message: Message, Valid(form): Valid<MessageEdit>) -> laravel::Result<Redirect> {
    update!(message { body: form.body }).await?;
    tracing::info!(message.id = message.id, "Message edited");

    share_change(message).await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    user: Authenticated<User>,
    workspace: Workspace,
    channel: Channel,
    message: Message,
) -> laravel::Result<Redirect> {
    user.authorize(MessagePolicy::delete, &message).await?;

    let files: Vec<String> = message
        .attachments()
        .get()
        .await?
        .into_iter()
        .flat_map(|attachment| [Some(attachment.path), attachment.thumbnail_path])
        .flatten()
        .collect();
    let message_id = message.id;
    tracing::info!(
        message.id = message_id,
        by_author = message.user_id == user.id,
        "Message deleted"
    );
    message.delete().await?;

    for file in &files {
        storage::delete(file).await?;
    }
    unread::forget(&workspace).await?;
    broadcast::event(MessageDeleted {
        channel_id: channel.id,
        message_id,
    })
    .to_others()
    .await?;
    inertia::flash("deleted", message_id)?;

    Ok(Redirect::back())
}

/// Sends a changed message, as the page shows it, to the other tabs on its channel, and to the tab
/// that changed it as flash data, so neither reloads the channel's history.
pub(crate) async fn share_change(mut message: Message) -> laravel::Result<()> {
    message
        .load((Message::user, Message::attachments, Message::reactions))
        .await?;
    inertia::flash("updated", &message)?;

    broadcast::event(MessageUpdated {
        channel_id: message.channel_id,
        message,
    })
    .to_others()
    .await
}

const PER_PAGE: u64 = 30;
/// How many newer messages show below one opened from search, keeping it on screen at the bottom.
const CONTEXT: usize = 2;

/// A page of the channel's history, newest first, starting at `until` when given.
pub(crate) async fn page(channel: &Channel, until: Option<i64>) -> laravel::Result<CursorPaginator<Message>> {
    channel
        .messages()
        .with((Message::user, Message::attachments, Message::reactions))
        .filter(until.map(|id| Message::id.le(id)))
        .order_by(Message::id.desc())
        .cursor_paginate(PER_PAGE)
        .await
}

/// Where history should start so `message` shows just above the bottom, or `None` when it
/// already does on the channel's newest page.
pub(crate) async fn history_end(channel: &Channel, message: i64) -> laravel::Result<Option<i64>> {
    let newer: Vec<i64> = channel
        .messages()
        .filter(Message::id.gt(message))
        .order_by(Message::id)
        .limit(CONTEXT as u64 + 1)
        .pluck(Message::id)
        .await?;

    Ok((newer.len() > CONTEXT).then(|| newer[CONTEXT - 1]))
}
