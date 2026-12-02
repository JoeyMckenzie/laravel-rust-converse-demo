use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Channel, Message, User, Workspace, WorkspacePolicy};
use crate::unread;

#[laravel::query]
pub struct MessageSearch {
    #[default]
    #[validate(max_length(200))]
    q: String,
}

/// Messages matching `q` across the workspace's channels, best match first.
pub async fn index(
    user: Authenticated<User>,
    workspace: Workspace,
    Query(search): Query<MessageSearch>,
) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let unread = unread::prop(&user, &workspace, None)?;
    let terms = search.q.trim().to_owned();
    let channel_ids: Vec<i64> = channels.iter().map(|channel| channel.id).collect();
    tracing::debug!(terms = terms.len(), "Messages searched");

    Ok(inertia::render(
        "search/index",
        props! {
            workspace,
            channels,
            unread => unread,
            q => &terms,
            if !terms.is_empty() {
                results => inertia::scroll_with(async move || {
                    Message::search(&terms)
                        .filter(Message::channel_id.is_in(channel_ids))
                        .with(Message::user)
                        .simple_paginate(20)
                        .await
                }),
            }
        },
    ))
}
