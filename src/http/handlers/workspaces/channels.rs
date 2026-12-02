pub mod messages;

use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::events::UnreadCountsChanged;
use crate::models::{Channel, User, Workspace, WorkspacePolicy};
use crate::unread;

#[laravel::input]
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
    tracing::debug!(messages = messages.len(), "Channel viewed");

    let changed = UnreadCountsChanged { user_id: user.id };
    let (reader, place, room) = (user.0.clone(), workspace.clone(), channel.clone());
    let unread = inertia::lazy(async move || unread::mark_read(&reader, &place, &room).await)
        .live(inertia::on(&changed)?)
        .throttle(2.seconds());

    Ok(inertia::render(
        "channels/show",
        props! { workspace, channels, channel, messages, unread => unread, canAddMembers => can_add_members },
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
