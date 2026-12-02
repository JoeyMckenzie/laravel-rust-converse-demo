use laravel::inertia::{self, Page};
use laravel::model::joined;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use ts_rs::TS;

use crate::http::props::{ChannelSummary, MemberSummary, WorkspaceSummary};
use crate::models::{Channel, Membership, Role, User, Workspace, WorkspacePolicy};
use crate::unread;

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct MembersProps {
    pub workspace: WorkspaceSummary,
    pub members: Vec<MemberSummary>,
    pub channels: Vec<ChannelSummary>,
    #[ts(type = "Record<number, number>")]
    pub unread: unread::Counts,
    pub can_add_members: bool,
}

#[laravel::input]
#[derive(TS)]
#[ts(export, export_to = "generated.ts")]
#[validate(authorize(WorkspacePolicy::add_member, route("workspace")))]
pub struct NewMember {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn index(user: Authenticated<User>, mut workspace: Workspace) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    workspace.load(Workspace::members).await?;
    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let can_add_members = user.can(WorkspacePolicy::add_member, &workspace).await?;
    let unread = unread::counts(&user, &workspace).await?;

    Ok(inertia::render(
        "members/index",
        MembersProps {
            workspace: (&workspace).into(),
            members: workspace.members.iter().map(MemberSummary::from).collect(),
            channels: channels.iter().map(ChannelSummary::from).collect(),
            unread,
            can_add_members,
        },
    ))
}

pub async fn store(workspace: Workspace, Valid(form): Valid<NewMember>) -> laravel::Result<Redirect> {
    let Some(member) = User::first_where(User::email.eq(&form.email)).await? else {
        tracing::debug!(email = %form.email, "No account to add as a member");
        invalid!(email => "No Converse account uses that email yet.");
    };

    if workspace.has_member(&member).await? {
        invalid!(email => "They're already a member of this workspace.");
    }

    workspace
        .members()
        .attach((&member, joined!(Membership { role: Role::Member })))
        .await?;
    tracing::info!(member.id = member.id, "Member added");

    inertia::flash("toast", format!("Added {} to {}.", member.name, workspace.name))?;

    Ok(Redirect::back())
}
