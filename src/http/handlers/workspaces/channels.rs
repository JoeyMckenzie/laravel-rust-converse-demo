pub mod messages;

use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use ts_rs::TS;

use crate::http::props::{ChannelSummary, MessageSummary, WorkspaceSummary};
use crate::models::{Channel, User, Workspace, WorkspacePolicy};
use crate::unread;

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChannelProps {
    pub workspace: WorkspaceSummary,
    pub channels: Vec<ChannelSummary>,
    pub channel: ChannelSummary,
    pub messages: Vec<MessageSummary>,
    #[ts(type = "Record<number, number>")]
    pub unread: unread::Counts,
    pub can_add_members: bool,
}

#[laravel::input]
#[derive(TS)]
#[ts(export, export_to = "generated.ts")]
#[validate(authorize(WorkspacePolicy::view, route("workspace")))]
pub struct NewChannel {
    #[transform(lowercase)]
    #[validate(
        required,
        max_length(80),
        regex(r"\A[a-z0-9][a-z0-9-]*\z").message("Use lowercase letters, numbers, and dashes.")
    )]
    name: String,
    #[validate(max_length(250))]
    topic: Option<String>,
}

pub async fn show(user: Authenticated<User>, workspace: Workspace, channel: Channel) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let can_add_members = user.can(WorkspacePolicy::add_member, &workspace).await?;
    let messages = messages::latest(&channel).await?;
    let unread = unread::mark_read(&user, &workspace, &channel).await?;
    tracing::debug!(
        messages = messages.len(),
        unread_channels = unread.len(),
        "Channel viewed"
    );

    Ok(inertia::render(
        "channels/show",
        ChannelProps {
            workspace: (&workspace).into(),
            channels: channels.iter().map(ChannelSummary::from).collect(),
            channel: (&channel).into(),
            messages: messages.iter().map(MessageSummary::from).collect(),
            unread,
            can_add_members,
        },
    ))
}

pub async fn store(workspace: Workspace, Valid(form): Valid<NewChannel>) -> laravel::Result<Redirect> {
    if workspace
        .channels()
        .filter(Channel::name.eq(&form.name))
        .exists()
        .await?
    {
        tracing::debug!(name = %form.name, "Channel name taken");
        invalid!(name => "This workspace already has a channel with that name.");
    }

    let channel =
        create!(workspace.channels() { name: &form.name, topic: form.topic.filter(|topic| !topic.is_empty()) }).await?;
    tracing::info!(channel.id = channel.id, channel.name = %channel.name, "Channel created");

    Ok(redirect!(show, &workspace, &channel))
}
