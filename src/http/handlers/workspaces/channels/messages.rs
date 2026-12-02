use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::pagination::CursorPaginator;
use laravel::prelude::*;
use laravel::{broadcast, db};

use crate::events::{MessageCreated, MessagePosted};
use crate::http::handlers::workspaces::channels;
use crate::jobs::GenerateThumbnail;
use crate::models::{Channel, Message, User, Workspace, WorkspacePolicy};

#[laravel::input]
#[validate(authorize(WorkspacePolicy::view, route("workspace")))]
pub struct NewMessage {
    #[validate(required_without(files), max_length(4000))]
    body: Option<String>,
    #[serde(default)]
    #[validate(max_items(5), file, max_kilobytes(10_240))]
    files: Vec<UploadedFile>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    workspace: Workspace,
    channel: Channel,
    Valid(form): Valid<NewMessage>,
) -> laravel::Result<Redirect> {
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

        message.load((Message::user, Message::attachments)).await?;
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

const PER_PAGE: u64 = 30;
/// How many newer messages show below one opened from search, keeping it on screen at the bottom.
const CONTEXT: usize = 2;

/// A page of the channel's history, newest first, starting at `until` when given.
pub(crate) async fn page(channel: &Channel, until: Option<i64>) -> laravel::Result<CursorPaginator<Message>> {
    channel
        .messages()
        .with((Message::user, Message::attachments))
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
