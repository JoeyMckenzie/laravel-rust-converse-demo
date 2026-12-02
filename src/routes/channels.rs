use laravel::broadcast::{Channels, Member};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Channel, User, Workspace, WorkspacePolicy};

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user}", user);
    channel.private("channels.{channel}", chat);
    channel.presence("workspaces.{workspace}", workspace);
}

async fn user(Params(id): Params<i64>, user: Authenticated<User>) -> bool {
    id == user.id
}

async fn chat(channel: Channel, user: Authenticated<User>) -> laravel::Result<bool> {
    let workspace = Workspace::find_or_fail(channel.workspace_id).await?;

    user.can(WorkspacePolicy::view, &workspace).await
}

async fn workspace(workspace: Workspace, user: Authenticated<User>) -> laravel::Result<Option<Member>> {
    if !user.can(WorkspacePolicy::view, &workspace).await? {
        return Ok(None);
    }

    Ok(Some(Member::new(
        user.id.to_string(),
        json!({ "id": user.id, "name": user.name }),
    )?))
}
