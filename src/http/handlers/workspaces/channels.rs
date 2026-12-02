pub mod messages;

use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Channel, User, Workspace, WorkspacePolicy};
use crate::unread;

/// Opens a channel at an older `message`, such as a search result, instead of at its newest.
#[laravel::query]
pub struct Position {
    message: Option<i64>,
}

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

pub async fn show(
    user: Authenticated<User>,
    workspace: Workspace,
    channel: Channel,
    Query(position): Query<Position>,
) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let until = match position.message {
        Some(message) => messages::history_end(&channel, message).await?,
        None => None,
    };
    let unread = unread::prop(&user, &workspace, Some(&channel))?;
    tracing::debug!(message = position.message, history = until.is_some(), "Channel viewed");

    let room = channel.clone();
    let messages = inertia::scroll_with(async move || messages::page(&room, until).await).match_on("data.id");

    Ok(inertia::render(
        "channels/show",
        props! {
            workspace,
            channels,
            channel,
            messages => messages,
            unread => unread,
            highlight => position.message,
            history => until.is_some(),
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
